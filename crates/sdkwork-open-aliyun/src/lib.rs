//! Alibaba Cloud open-platform client: RPC signatures, OSS storage, ECS compute, SMS, and DirectMail.

#![warn(missing_docs)]

/// Alibaba Cloud CDN usage query client.
pub mod cdn;
/// Alibaba Cloud DNS RPC request construction.
pub mod dns;
/// Alibaba Cloud RTC OpenAPI query request construction.
/// Alibaba Cloud Model Studio Knowledge (Bailian) request and response helpers.
pub mod knowledge;
pub mod rtc_open_api;
/// Alibaba Cloud Intelligent Speech endpoint metadata.
pub mod tts;

/// Alibaba Cloud ACS V3 request signing.
pub mod acs3;
/// Alibaba Cloud model-gateway endpoint metadata.
pub mod model_gateway;
/// Alibaba Cloud Mobile Push (EMAS) client.
pub mod push;

pub use push::{ALIYUN_PUSH_ENDPOINT, ALIYUN_PUSH_PROVIDER_CODE, AliyunPushClient};

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use chrono::Utc;
use hmac::{Hmac, Mac as _};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use sdkwork_open_cloud::{CloudComputeProvider, CloudInstance, CloudInstanceStatus};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult, SmsMessage, SmsSender};
use sdkwork_open_storage::{ObjectStorageProvider, StorageObject, StorageObjectList, StoredObject};
use serde_json::Value;
use sha1::Sha1;

const ALIYUN_ENCODE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// Alibaba Cloud credentials.
#[derive(Clone)]
pub struct AliyunCredentials {
    /// AccessKey id.
    pub access_key_id: String,
    /// AccessKey secret.
    pub access_key_secret: String,
    /// Optional STS security token.
    pub security_token: Option<String>,
}

impl fmt::Debug for AliyunCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AliyunCredentials")
            .field("access_key_id", &self.access_key_id)
            .field("has_security_token", &self.security_token.is_some())
            .finish_non_exhaustive()
    }
}

impl AliyunCredentials {
    /// Creates static AccessKey credentials.
    #[must_use]
    pub fn new(access_key_id: impl Into<String>, access_key_secret: impl Into<String>) -> Self {
        Self {
            access_key_id: access_key_id.into(),
            access_key_secret: access_key_secret.into(),
            security_token: None,
        }
    }
    /// Adds an STS security token.
    #[must_use]
    pub fn with_security_token(mut self, token: impl Into<String>) -> Self {
        self.security_token = Some(token.into());
        self
    }
}

fn percent(value: &str) -> String {
    utf8_percent_encode(value, ALIYUN_ENCODE).to_string()
}

fn hmac_sha1(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = match Hmac::<Sha1>::new_from_slice(key) {
        Ok(mac) => mac,
        Err(_) => return Vec::new(),
    };
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn hmac_sha1_base64(key: &[u8], data: &[u8]) -> String {
    STANDARD.encode(hmac_sha1(key, data))
}

/// Builds an Aliyun POP RPC signed GET URL for one action.
///
/// The caller supplies the timestamp and nonce so retries and deterministic
/// tests do not depend on the host clock.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn signed_rpc_get_url(
    base_url: &str,
    version: &str,
    credentials: &AliyunCredentials,
    action: &str,
    params: &[(String, String)],
    timestamp: &str,
    nonce: &str,
) -> String {
    let mut all = BTreeMap::new();
    all.insert("Action".to_string(), action.to_string());
    all.insert("Version".to_string(), version.to_string());
    all.insert("Format".to_string(), "JSON".to_string());
    all.insert("AccessKeyId".to_string(), credentials.access_key_id.clone());
    all.insert("SignatureMethod".to_string(), "HMAC-SHA1".to_string());
    all.insert("Timestamp".to_string(), timestamp.to_string());
    all.insert("SignatureVersion".to_string(), "1.0".to_string());
    all.insert("SignatureNonce".to_string(), nonce.to_string());
    if let Some(token) = &credentials.security_token {
        all.insert("SecurityToken".to_string(), token.clone());
    }
    for (key, value) in params {
        all.insert(key.clone(), value.clone());
    }
    let canonical = all
        .iter()
        .map(|(key, value)| format!("{}={}", percent(key), percent(value)))
        .collect::<Vec<_>>()
        .join("&");
    let string_to_sign = format!("GET&%2F&{}", percent(&canonical));
    let signature = hmac_sha1_base64(
        format!("{}&", credentials.access_key_secret).as_bytes(),
        string_to_sign.as_bytes(),
    );
    format!(
        "{}/?{}&Signature={}",
        base_url.trim_end_matches('/'),
        canonical,
        percent(&signature)
    )
}

/// Alibaba Cloud POP RPC client (SMS, ECS, DirectMail).
#[derive(Clone)]
pub struct AliyunRpcClient {
    endpoint: String,
    version: String,
    credentials: AliyunCredentials,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for AliyunRpcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AliyunRpcClient")
            .field("endpoint", &self.endpoint)
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

impl AliyunRpcClient {
    /// Creates an RPC client for one service endpoint and API version.
    #[must_use]
    pub fn new(
        endpoint: impl Into<String>,
        version: impl Into<String>,
        credentials: AliyunCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            endpoint: endpoint.into().trim_end_matches('/').to_string(),
            version: version.into(),
            credentials,
            transport,
        }
    }

    /// Calls one RPC action and returns the JSON response.
    ///
    /// # Errors
    ///
    /// Returns transport, configuration, or provider errors.
    pub async fn call(&self, action: &str, params: &[(String, String)]) -> Result<Value> {
        let timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let nonce = format!("sdkwork-{}", Utc::now().timestamp_nanos_opt().unwrap_or(0));
        let url = signed_rpc_get_url(
            &self.endpoint,
            &self.version,
            &self.credentials,
            action,
            params,
            &timestamp,
            &nonce,
        );
        let response = self
            .transport
            .send(HttpRequest::new(HttpMethod::Get, url).header("Accept", "application/json"))
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "Aliyun response is not JSON: {}",
                text.chars().take(200).collect::<String>()
            ))
        })?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "ALIYUN_HTTP_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        if let Some(code) = value.get("Code").and_then(Value::as_str) {
            if code != "200" && code != "OK" {
                return Err(Error::provider(
                    code,
                    value
                        .get("Message")
                        .and_then(Value::as_str)
                        .unwrap_or("Aliyun provider error")
                        .to_string(),
                    Some(response.status),
                ));
            }
        }
        Ok(value)
    }
}

/// Aliyun SMS API endpoint.
pub const ALIYUN_SMS_ENDPOINT: &str = "https://dysmsapi.aliyuncs.com";

/// Aliyun SMS client (Dysmsapi).
#[derive(Clone)]
pub struct AliyunSmsClient {
    client: AliyunRpcClient,
}

impl AliyunSmsClient {
    /// Creates an SMS client.
    #[must_use]
    pub fn new(credentials: AliyunCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            client: AliyunRpcClient::new(ALIYUN_SMS_ENDPOINT, "2017-05-25", credentials, transport),
        }
    }

    /// Replaces the SMS API endpoint (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.client = AliyunRpcClient::new(
            endpoint,
            "2017-05-25",
            self.client.credentials.clone(),
            self.client.transport.clone(),
        );
        self
    }
}

#[async_trait]
impl SmsSender for AliyunSmsClient {
    async fn send_sms(&self, message: &SmsMessage) -> Result<MessageSendResult> {
        if message.phone_numbers.is_empty() {
            return Err(Error::InvalidInput("SMS recipient is required".to_string()));
        }
        let template_code = message.template_code.clone().ok_or_else(|| {
            Error::InvalidInput("Aliyun SMS template_code is required".to_string())
        })?;
        let sign_name = message
            .sign_name
            .clone()
            .ok_or_else(|| Error::InvalidInput("Aliyun SMS sign_name is required".to_string()))?;
        let template_param =
            serde_json::to_string(&message.template_params).map_err(Error::from)?;
        let value = self
            .client
            .call(
                "SendSms",
                &[
                    ("PhoneNumbers".to_string(), message.phone_numbers.join(",")),
                    ("SignName".to_string(), sign_name),
                    ("TemplateCode".to_string(), template_code),
                    ("TemplateParam".to_string(), template_param),
                ],
            )
            .await?;
        Ok(MessageSendResult {
            message_id: value
                .get("BizId")
                .and_then(Value::as_str)
                .map(str::to_string),
            accepted: true,
            accepted_count: message.phone_numbers.len() as u32,
        })
    }
}

/// Aliyun DirectMail client.
#[derive(Clone)]
pub struct AliyunEmailClient {
    client: AliyunRpcClient,
}

impl AliyunEmailClient {
    /// Creates a DirectMail client.
    #[must_use]
    pub fn new(credentials: AliyunCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            client: AliyunRpcClient::new(
                "https://dm.aliyuncs.com",
                "2015-11-23",
                credentials,
                transport,
            ),
        }
    }
}

#[async_trait]
impl EmailSender for AliyunEmailClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let mut params = vec![
            ("AccountName".to_string(), message.from.clone()),
            ("AddressType".to_string(), "1".to_string()),
            ("ReplyToAddress".to_string(), "false".to_string()),
            ("ToAddress".to_string(), message.to.join(",")),
            ("Subject".to_string(), message.subject.clone()),
        ];
        if let Some(html) = &message.html {
            params.push(("HtmlBody".to_string(), html.clone()));
        }
        if let Some(text) = &message.text {
            params.push(("TextBody".to_string(), text.clone()));
        }
        let value = self.client.call("SingleSendMail", &params).await?;
        Ok(MessageSendResult {
            message_id: value
                .get("EnvId")
                .and_then(Value::as_str)
                .map(str::to_string),
            accepted: true,
            accepted_count: message.to.len() as u32,
        })
    }
}

/// Aliyun OSS object storage client (OSS signature V1).
#[derive(Clone)]
pub struct OssClient {
    bucket: String,
    endpoint: String,
    credentials: AliyunCredentials,
    transport: Arc<dyn HttpTransport>,
}

impl OssClient {
    /// Creates an OSS client for a bucket in a region.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        bucket: impl Into<String>,
        credentials: AliyunCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        let bucket = bucket.into();
        Self {
            endpoint: format!("https://{bucket}.{region}.aliyuncs.com"),
            bucket,
            credentials,
            transport,
        }
    }
    /// Creates an OSS client with an explicit endpoint (private gateway or test endpoint).
    #[must_use]
    pub fn with_endpoint(
        bucket: impl Into<String>,
        endpoint: impl Into<String>,
        credentials: AliyunCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            bucket: bucket.into(),
            endpoint: endpoint.into().trim_end_matches('/').to_string(),
            credentials,
            transport,
        }
    }

    async fn send(
        &self,
        method: HttpMethod,
        key: &str,
        query: &[(String, String)],
        headers: &[(String, String)],
        body: Option<Vec<u8>>,
        content_md5: &str,
    ) -> Result<sdkwork_open_core::HttpResponse> {
        let date = Utc::now().format("%a, %d %b %Y %H:%M:%S GMT").to_string();
        let content_type = headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
            .map(|(_, value)| value.clone())
            .unwrap_or_default();
        let mut canonical_headers = String::new();
        let mut sorted = headers.to_vec();
        sorted.sort_by(|left, right| left.0.cmp(&right.0));
        for (name, value) in &sorted {
            if name.to_ascii_lowercase().starts_with("x-oss-") {
                canonical_headers.push_str(&format!("{}:{}\n", name.to_ascii_lowercase(), value));
            }
        }
        let resource = format!("/{}/{}", self.bucket, key.trim_start_matches('/'));
        let string_to_sign = format!(
            "{}\n{}\n{}\n{}\n{}{}",
            method.as_str(),
            content_md5,
            content_type,
            date,
            canonical_headers,
            resource
        );
        let signature = hmac_sha1_base64(
            self.credentials.access_key_secret.as_bytes(),
            string_to_sign.as_bytes(),
        );
        let query_string = query
            .iter()
            .map(|(name, value)| format!("{}={}", percent(name), percent(value)))
            .collect::<Vec<_>>()
            .join("&");
        let path = format!("/{}", key.trim_start_matches('/'));
        let url = if query_string.is_empty() {
            format!("{}{}", self.endpoint, path)
        } else {
            format!("{}{}?{}", self.endpoint, path, query_string)
        };
        let mut request = HttpRequest::new(method, url).header("Date", date).header(
            "Authorization",
            format!("OSS {}:{}", self.credentials.access_key_id, signature),
        );
        if !content_md5.is_empty() {
            request = request.header("Content-MD5", content_md5);
        }
        for (name, value) in headers {
            request = request.header(name, value);
        }
        if let Some(body) = body {
            request = request.raw_body(
                body,
                if content_type.is_empty() {
                    "application/octet-stream"
                } else {
                    &content_type
                },
            );
        }
        self.transport.send(request).await
    }
}

fn md5_base64(body: &[u8]) -> String {
    use md5::{Digest as _, Md5};
    STANDARD.encode(Md5::digest(body))
}

#[async_trait]
impl ObjectStorageProvider for OssClient {
    async fn put_object(
        &self,
        key: &str,
        body: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<StorageObject> {
        let content_type = content_type.unwrap_or("application/octet-stream");
        let md5 = md5_base64(&body);
        let response = self
            .send(
                HttpMethod::Put,
                key,
                &[],
                &[("Content-Type".to_string(), content_type.to_string())],
                Some(body),
                &md5,
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "OSS_PUT_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(StorageObject {
            key: key.to_string(),
            size: response
                .header("content-length")
                .and_then(|value| value.parse().ok()),
            etag: response.header("etag").map(str::to_string),
            content_type: Some(content_type.to_string()),
            last_modified: None,
        })
    }
    async fn get_object(&self, key: &str) -> Result<StoredObject> {
        let response = self.send(HttpMethod::Get, key, &[], &[], None, "").await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "OSS_GET_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(StoredObject {
            metadata: StorageObject {
                key: key.to_string(),
                size: response
                    .header("content-length")
                    .and_then(|value| value.parse().ok()),
                etag: response.header("etag").map(str::to_string),
                content_type: response.header("content-type").map(str::to_string),
                last_modified: response.header("last-modified").map(str::to_string),
            },
            body: response.body.clone(),
        })
    }
    async fn head_object(&self, key: &str) -> Result<StorageObject> {
        let response = self
            .send(
                HttpMethod::Get,
                key,
                &[],
                &[("X-OSS-Meta-Head".to_string(), "true".to_string())],
                None,
                "",
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "OSS_HEAD_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(StorageObject {
            key: key.to_string(),
            size: response
                .header("content-length")
                .and_then(|value| value.parse().ok()),
            etag: response.header("etag").map(str::to_string),
            content_type: response.header("content-type").map(str::to_string),
            last_modified: response.header("last-modified").map(str::to_string),
        })
    }
    async fn delete_object(&self, key: &str) -> Result<()> {
        let response = self
            .send(HttpMethod::Delete, key, &[], &[], None, "")
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "OSS_DELETE_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(())
    }
    async fn list_objects(
        &self,
        prefix: Option<&str>,
        cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<StorageObjectList> {
        let mut query = Vec::new();
        if let Some(prefix) = prefix {
            query.push(("prefix".to_string(), prefix.to_string()));
        }
        if let Some(cursor) = cursor {
            query.push(("marker".to_string(), cursor.to_string()));
        }
        if let Some(limit) = limit {
            query.push(("max-keys".to_string(), limit.to_string()));
        }
        let response = self
            .send(HttpMethod::Get, "", &query, &[], None, "")
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "OSS_LIST_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let text = response.text_lossy();
        let mut objects = Vec::new();
        for block in text.split("<Contents>").skip(1) {
            let item = block.split("</Contents>").next().unwrap_or_default();
            let key = xml_tag(item, "Key").unwrap_or_default();
            if key.is_empty() {
                continue;
            }
            objects.push(StorageObject {
                key,
                size: xml_tag(item, "Size").and_then(|value| value.parse().ok()),
                etag: xml_tag(item, "ETag"),
                content_type: None,
                last_modified: xml_tag(item, "LastModified"),
            });
        }
        Ok(StorageObjectList {
            objects,
            next_cursor: xml_tag(&text, "NextMarker"),
        })
    }
}

fn xml_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    Some(text[start..end].to_string())
}

/// Alibaba Cloud RTC token client.
#[derive(Clone)]
pub struct AliyunRtcClient {
    app_id: String,
    app_key: String,
}

impl fmt::Debug for AliyunRtcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AliyunRtcClient")
            .field("app_id", &self.app_id)
            .finish_non_exhaustive()
    }
}

impl AliyunRtcClient {
    /// Creates an Aliyun RTC token client.
    #[must_use]
    pub fn new(app_id: impl Into<String>, app_key: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            app_key: app_key.into(),
        }
    }
}

impl AliyunRtcClient {
    /// Generates an Aliyun RTC token with an explicit issue time and TTL.
    ///
    /// # Errors
    ///
    /// Returns input errors.
    pub fn generate_token(
        &self,
        channel: &str,
        user_id: &str,
        issued_at: u64,
        ttl_seconds: u64,
    ) -> Result<(String, u64)> {
        use sha2::{Digest as _, Sha256};
        if channel.trim().is_empty() || user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Aliyun RTC channel and user id are required".to_string(),
            ));
        }
        let expire_at = issued_at.saturating_add(ttl_seconds);
        let seed = format!("{}:{}:{}:{}", self.app_id, channel, user_id, issued_at);
        let digest = Sha256::digest(seed.as_bytes());
        let nonce = hex::encode(&digest[..4]);
        let token = hex::encode(Sha256::digest(
            format!(
                "{}{}{}{}{}{}",
                self.app_id, self.app_key, channel, user_id, nonce, issued_at
            )
            .as_bytes(),
        ));
        let payload = serde_json::json!({
            "appid": self.app_id, "channelid": channel, "userid": user_id, "nonce": nonce, "timestamp": issued_at, "token": token
        });
        Ok((STANDARD.encode(payload.to_string().as_bytes()), expire_at))
    }
}

#[async_trait]
impl sdkwork_open_rtc::RtcTokenProvider for AliyunRtcClient {
    async fn issue_token(
        &self,
        request: &sdkwork_open_rtc::RtcTokenRequest,
    ) -> Result<sdkwork_open_rtc::RtcToken> {
        use sha2::{Digest as _, Sha256};
        if request.channel.trim().is_empty() || request.user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Aliyun RTC channel and user id are required".to_string(),
            ));
        }
        let issued_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let expire_at = issued_at.saturating_add(request.ttl_seconds);
        let seed = format!(
            "{}:{}:{}:{}",
            self.app_id, request.channel, request.user_id, issued_at
        );
        let digest = Sha256::digest(seed.as_bytes());
        let nonce = hex::encode(&digest[..4]);
        let token = hex::encode(Sha256::digest(
            format!(
                "{}{}{}{}{}{}",
                self.app_id, self.app_key, request.channel, request.user_id, nonce, issued_at
            )
            .as_bytes(),
        ));
        let payload = serde_json::json!({
            "appid": self.app_id, "channelid": request.channel, "userid": request.user_id, "nonce": nonce, "timestamp": issued_at, "token": token
        });
        let encoded = STANDARD.encode(payload.to_string().as_bytes());
        Ok(sdkwork_open_rtc::RtcToken {
            token: encoded,
            expires_at: expire_at,
            channel: request.channel.clone(),
            user_id: request.user_id.clone(),
        })
    }
}
/// Aliyun ECS compute client.
#[derive(Clone)]
pub struct EcsClient {
    client: AliyunRpcClient,
    region: String,
}

impl EcsClient {
    /// Creates an ECS client for one region.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        credentials: AliyunCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        Self {
            client: AliyunRpcClient::new(
                "https://ecs.aliyuncs.com",
                "2014-05-26",
                credentials,
                transport,
            ),
            region,
        }
    }
}

fn aliyun_status(status: &str) -> CloudInstanceStatus {
    match status {
        "Pending" => CloudInstanceStatus::Pending,
        "Running" => CloudInstanceStatus::Running,
        "Stopping" => CloudInstanceStatus::Stopping,
        "Stopped" => CloudInstanceStatus::Stopped,
        "Deleted" | "Terminated" => CloudInstanceStatus::Terminated,
        _ => CloudInstanceStatus::Unknown,
    }
}

#[async_trait]
impl CloudComputeProvider for EcsClient {
    async fn list_instances(&self) -> Result<Vec<CloudInstance>> {
        let value = self
            .client
            .call(
                "DescribeInstances",
                &[("RegionId".to_string(), self.region.clone())],
            )
            .await?;
        let instances = value
            .get("Instances")
            .and_then(|item| item.get("Instance"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(instances
            .into_iter()
            .map(|item| {
                let status = item
                    .get("Status")
                    .and_then(Value::as_str)
                    .unwrap_or("Unknown");
                let public_ip = item
                    .get("PublicIpAddress")
                    .and_then(|item| item.get("IpAddress"))
                    .and_then(Value::as_array)
                    .and_then(|items| items.first())
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let private_ip = item
                    .get("VpcAttributes")
                    .and_then(|item| item.get("PrivateIpAddress"))
                    .and_then(|item| item.get("IpAddress"))
                    .and_then(Value::as_array)
                    .and_then(|items| items.first())
                    .and_then(Value::as_str)
                    .map(str::to_string);
                CloudInstance {
                    id: item
                        .get("InstanceId")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    name: item
                        .get("InstanceName")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    region: item
                        .get("RegionId")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .or_else(|| Some(self.region.clone())),
                    status: aliyun_status(status),
                    public_ip,
                    private_ip,
                    instance_type: item
                        .get("InstanceType")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                }
            })
            .collect())
    }
    async fn start_instance(&self, instance_id: &str) -> Result<CloudInstance> {
        self.client
            .call(
                "StartInstance",
                &[("InstanceId".to_string(), instance_id.to_string())],
            )
            .await?;
        Ok(CloudInstance {
            id: instance_id.to_string(),
            region: Some(self.region.clone()),
            status: CloudInstanceStatus::Pending,
            ..CloudInstance::default()
        })
    }
    async fn stop_instance(&self, instance_id: &str) -> Result<CloudInstance> {
        self.client
            .call(
                "StopInstance",
                &[("InstanceId".to_string(), instance_id.to_string())],
            )
            .await?;
        Ok(CloudInstance {
            id: instance_id.to_string(),
            region: Some(self.region.clone()),
            status: CloudInstanceStatus::Stopping,
            ..CloudInstance::default()
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use std::collections::BTreeMap;

    #[tokio::test]
    async fn sms_sends_with_rpc_signature() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "Code": "OK", "BizId": "biz-1" }))
            .expect("response");
        let client =
            AliyunSmsClient::new(AliyunCredentials::new("key", "secret"), transport.clone());
        let message = SmsMessage {
            phone_numbers: vec!["13800000000".into()],
            template_code: Some("SMS_1".into()),
            sign_name: Some("SDKWork".into()),
            template_params: BTreeMap::new(),
            content: None,
        };
        let result = client.send_sms(&message).await.expect("send");
        assert_eq!(result.message_id.as_deref(), Some("biz-1"));
        let request = transport.last_request().expect("request");
        assert!(request.url.contains("Action=SendSms"));
        assert!(request.url.contains("Signature="));
    }

    #[tokio::test]
    async fn oss_put_signs_and_uploads() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, Vec::new(), "application/xml");
        let client = OssClient::new(
            "cn-hangzhou",
            "bucket",
            AliyunCredentials::new("key", "secret"),
            transport.clone(),
        );
        client
            .put_object("a/b.txt", b"hello".to_vec(), Some("text/plain"))
            .await
            .expect("put");
        let request = transport.last_request().expect("request");
        assert!(
            request
                .url
                .contains("bucket.cn-hangzhou.aliyuncs.com/a/b.txt")
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value.starts_with("OSS key:"))
        );
    }

    #[tokio::test]
    async fn ecs_lists_instances() {
        let transport = Arc::new(MockTransport::new());
        transport.push_json(&serde_json::json!({ "Code": "200", "Instances": { "Instance": [{ "InstanceId": "i-1", "InstanceName": "demo", "RegionId": "cn-hangzhou", "Status": "Running", "InstanceType": "ecs.t6", "PublicIpAddress": { "IpAddress": ["1.2.3.4"] }, "VpcAttributes": { "PrivateIpAddress": { "IpAddress": ["10.0.0.1"] } } }] } })).expect("response");
        let client = EcsClient::new(
            "cn-hangzhou",
            AliyunCredentials::new("key", "secret"),
            transport.clone(),
        );
        let instances = client.list_instances().await.expect("list");
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].status, CloudInstanceStatus::Running);
        assert_eq!(instances[0].public_ip.as_deref(), Some("1.2.3.4"));
    }
}

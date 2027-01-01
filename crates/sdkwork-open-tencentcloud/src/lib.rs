//! Tencent Cloud open-platform client: TC3 signing, COS storage, CVM compute, SMS, and SES.

#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine as _;
use chrono::Utc;
use hmac::{Hmac, Mac as _};
use sdkwork_open_cloud::{CloudComputeProvider, CloudInstance, CloudInstanceStatus};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult, SmsMessage, SmsSender};
use sdkwork_open_storage::{ObjectStorageProvider, StorageObject, StorageObjectList, StoredObject};
use serde_json::Value;
use sha2::Sha256;

/// Tencent Cloud CDN usage query client.
pub mod cdn;
/// Tencent Cloud LKEAP knowledge retrieval request construction.
pub mod knowledge;
/// Tencent Cloud RTC OpenAPI request construction.
pub mod rtc_open_api;
/// Tencent Cloud TC3 request signing.
pub mod tc3;

/// Tencent Cloud TRTC API endpoint.
pub const TENCENT_TRTC_ENDPOINT: &str = "https://trtc.tencentcloudapi.com";
/// Tencent Cloud TRTC API host.
pub const TENCENT_TRTC_HOST: &str = "trtc.tencentcloudapi.com";

/// Tencent Cloud SMS API endpoint.
pub const TENCENT_SMS_ENDPOINT: &str = "https://sms.tencentcloudapi.com";

/// Tencent Cloud credentials.
#[derive(Clone)]
pub struct TencentCloudCredentials {
    /// Secret id.
    pub secret_id: String,
    /// Secret key.
    pub secret_key: String,
    /// Optional temporary session token.
    pub token: Option<String>,
}

impl fmt::Debug for TencentCloudCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TencentCloudCredentials")
            .field("secret_id", &self.secret_id)
            .field("has_token", &self.token.is_some())
            .finish_non_exhaustive()
    }
}

impl TencentCloudCredentials {
    /// Creates static credentials.
    #[must_use]
    pub fn new(secret_id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self {
            secret_id: secret_id.into(),
            secret_key: secret_key.into(),
            token: None,
        }
    }
    /// Adds a temporary session token.
    #[must_use]
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }
}

/// Tencent Cloud TC3 signed client for one service.
#[derive(Clone)]
pub struct TencentCloudClient {
    service: String,
    endpoint: String,
    region: Option<String>,
    credentials: TencentCloudCredentials,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for TencentCloudClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TencentCloudClient")
            .field("service", &self.service)
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

impl TencentCloudClient {
    /// Creates a client for one service endpoint and optional region.
    #[must_use]
    pub fn new(
        service: impl Into<String>,
        endpoint: impl Into<String>,
        region: Option<String>,
        credentials: TencentCloudCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            service: service.into(),
            endpoint: endpoint.into().trim_end_matches('/').to_string(),
            region,
            credentials,
            transport,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sign(
        &self,
        method: &str,
        host: &str,
        path: &str,
        query: &str,
        payload: &[u8],
        timestamp: i64,
        extra_headers: &[(String, String)],
    ) -> BTreeMap<String, String> {
        let date = Utc::now().format("%Y-%m-%d").to_string();
        tc3::sign_request(
            &self.service,
            &self.credentials.secret_id,
            &self.credentials.secret_key,
            method,
            host,
            path,
            query,
            payload,
            timestamp,
            &date,
            extra_headers,
        )
    }

    /// Sends a signed request to any Tencent Cloud API endpoint.
    ///
    /// # Errors
    ///
    /// Returns transport, URL, or provider errors.
    pub async fn send(
        &self,
        method: HttpMethod,
        path: &str,
        query: &[(String, String)],
        headers: &[(String, String)],
        body: Option<Vec<u8>>,
    ) -> Result<sdkwork_open_core::HttpResponse> {
        let host = url::Url::parse(&self.endpoint)
            .map_err(|error| Error::InvalidInput(error.to_string()))?
            .host_str()
            .unwrap_or_default()
            .to_string();
        let query_string = query
            .iter()
            .map(|(key, value)| format!("{}={}", key, value))
            .collect::<Vec<_>>()
            .join("&");
        let url = if query_string.is_empty() {
            format!("{}{}", self.endpoint, path)
        } else {
            format!("{}{}?{}", self.endpoint, path, query_string)
        };
        let payload = body.clone().unwrap_or_default();
        let timestamp = Utc::now().timestamp();
        let signed = self.sign(
            method.as_str(),
            &host,
            path,
            &query_string,
            &payload,
            timestamp,
            headers,
        );
        let mut request = HttpRequest::new(method, url);
        for (name, value) in signed {
            request = request.header(name, value);
        }
        for (name, value) in headers {
            request = request.header(name, value);
        }
        if let Some(body) = body {
            request = request.raw_body(body, "application/json; charset=utf-8");
        }
        self.transport.send(request).await
    }

    /// Calls one JSON action on the service.
    ///
    /// # Errors
    ///
    /// Returns transport or provider errors.
    pub async fn call(&self, action: &str, version: &str, payload: &Value) -> Result<Value> {
        let mut headers = vec![
            ("X-TC-Action".to_string(), action.to_string()),
            ("X-TC-Version".to_string(), version.to_string()),
        ];
        if let Some(region) = &self.region {
            headers.push(("X-TC-Region".to_string(), region.clone()));
        }
        if let Some(token) = &self.credentials.token {
            headers.push(("X-TC-Token".to_string(), token.clone()));
        }
        let response = self
            .send(
                HttpMethod::Post,
                "/",
                &[],
                &headers,
                Some(serde_json::to_vec(payload)?),
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "Tencent response is not JSON: {}",
                text.chars().take(200).collect::<String>()
            ))
        })?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "TENCENT_HTTP_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        if let Some(error) = value.get("Response").and_then(|item| item.get("Error")) {
            return Err(Error::provider(
                error
                    .get("Code")
                    .and_then(Value::as_str)
                    .unwrap_or("TENCENT_ERROR"),
                error
                    .get("Message")
                    .and_then(Value::as_str)
                    .unwrap_or("Tencent provider error")
                    .to_string(),
                Some(response.status),
            ));
        }
        Ok(value.get("Response").cloned().unwrap_or(value))
    }
}

/// Tencent Cloud SMS client.
#[derive(Clone)]
pub struct TencentSmsClient {
    client: TencentCloudClient,
    sdk_app_id: String,
}

impl TencentSmsClient {
    /// Creates an SMS client; `sdk_app_id` is the Tencent SMS application id.
    #[must_use]
    pub fn new(
        credentials: TencentCloudCredentials,
        sdk_app_id: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            client: TencentCloudClient::new(
                "sms",
                TENCENT_SMS_ENDPOINT,
                Some("ap-guangzhou".to_string()),
                credentials,
                transport,
            ),
            sdk_app_id: sdk_app_id.into(),
        }
    }

    /// Replaces the SMS API endpoint and region (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>, region: impl Into<String>) -> Self {
        self.client = TencentCloudClient::new(
            "sms",
            endpoint,
            Some(region.into()),
            self.client.credentials.clone(),
            self.client.transport.clone(),
        );
        self
    }
}

#[async_trait]
impl SmsSender for TencentSmsClient {
    async fn send_sms(&self, message: &SmsMessage) -> Result<MessageSendResult> {
        if message.phone_numbers.is_empty() {
            return Err(Error::InvalidInput("SMS recipient is required".to_string()));
        }
        let template_id = message.template_code.clone().ok_or_else(|| {
            Error::InvalidInput("Tencent SMS template_code is required".to_string())
        })?;
        let sign_name = message
            .sign_name
            .clone()
            .ok_or_else(|| Error::InvalidInput("Tencent SMS sign_name is required".to_string()))?;
        let params: Vec<String> = message.template_params.values().cloned().collect();
        let payload = serde_json::json!({
            "SmsSdkAppId": self.sdk_app_id,
            "SignName": sign_name,
            "TemplateId": template_id,
            "TemplateParamSet": params,
            "PhoneNumberSet": message.phone_numbers.iter().map(|phone| if phone.starts_with('+') { phone.clone() } else { format!("+86{phone}") }).collect::<Vec<_>>()
        });
        let value = self.client.call("SendSms", "2021-01-11", &payload).await?;
        let first_status = value
            .get("SendStatusSet")
            .and_then(Value::as_array)
            .and_then(|items| items.first());
        if let Some(status) = first_status {
            let code = status
                .get("Code")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !code.is_empty() && code != "Ok" {
                let message = status
                    .get("Message")
                    .and_then(Value::as_str)
                    .unwrap_or("Tencent SMS rejected the message");
                return Err(Error::provider(code, message.to_string(), None));
            }
        }
        let id = first_status
            .and_then(|item| item.get("SerialNo"))
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok(MessageSendResult {
            message_id: id,
            accepted: true,
            accepted_count: message.phone_numbers.len() as u32,
        })
    }
}

/// Tencent Cloud SES email client.
#[derive(Clone)]
pub struct TencentSesClient {
    client: TencentCloudClient,
}

impl TencentSesClient {
    /// Creates an SES client.
    #[must_use]
    pub fn new(
        credentials: TencentCloudCredentials,
        region: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            client: TencentCloudClient::new(
                "ses",
                "https://ses.tencentcloudapi.com",
                Some(region.into()),
                credentials,
                transport,
            ),
        }
    }
}

#[async_trait]
impl EmailSender for TencentSesClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let mut payload = serde_json::json!({
            "FromEmailAddress": message.from,
            "Destination": message.to,
            "Subject": message.subject
        });
        if let Some(html) = &message.html {
            payload["Simple"] = serde_json::json!({ "Html": html });
        }
        if let Some(text) = &message.text {
            payload["Simple"]["Text"] = serde_json::json!(text);
        }
        let value = self
            .client
            .call("SendEmail", "2020-10-02", &payload)
            .await?;
        Ok(MessageSendResult {
            message_id: value
                .get("MessageId")
                .and_then(Value::as_str)
                .map(str::to_string),
            accepted: true,
            accepted_count: message.to.len() as u32,
        })
    }
}

/// Tencent Cloud COS object storage client.
#[derive(Clone)]
pub struct CosClient {
    endpoint: String,
    region: String,
    credentials: TencentCloudCredentials,
    transport: Arc<dyn HttpTransport>,
}

impl CosClient {
    /// Creates a COS client for a bucket and region.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        bucket: impl Into<String>,
        credentials: TencentCloudCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        let bucket = bucket.into();
        let endpoint = format!("https://{bucket}.cos.{region}.myqcloud.com");
        Self {
            endpoint,
            region,
            credentials,
            transport,
        }
    }
    /// Creates a COS client with an explicit endpoint.
    #[must_use]
    pub fn with_endpoint(
        region: impl Into<String>,
        bucket: impl Into<String>,
        endpoint: impl Into<String>,
        credentials: TencentCloudCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let _ = bucket;
        Self {
            endpoint: endpoint.into().trim_end_matches('/').to_string(),
            region: region.into(),
            credentials,
            transport,
        }
    }
    fn client(&self) -> TencentCloudClient {
        TencentCloudClient::new(
            "cos",
            self.endpoint.clone(),
            Some(self.region.clone()),
            self.credentials.clone(),
            self.transport.clone(),
        )
    }
    fn object_path(&self, key: &str) -> String {
        format!("/{}", key.trim_start_matches('/'))
    }
}

#[async_trait]
impl ObjectStorageProvider for CosClient {
    async fn put_object(
        &self,
        key: &str,
        body: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<StorageObject> {
        let response = self
            .client()
            .send(
                HttpMethod::Put,
                &self.object_path(key),
                &[],
                &[(
                    "content-type".to_string(),
                    content_type
                        .unwrap_or("application/octet-stream")
                        .to_string(),
                )],
                Some(body),
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "COS_PUT_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(StorageObject {
            key: key.to_string(),
            etag: response.header("etag").map(str::to_string),
            size: response
                .header("content-length")
                .and_then(|value| value.parse().ok()),
            content_type: content_type.map(str::to_string),
            last_modified: None,
        })
    }
    async fn get_object(&self, key: &str) -> Result<StoredObject> {
        let response = self
            .client()
            .send(HttpMethod::Get, &self.object_path(key), &[], &[], None)
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "COS_GET_ERROR",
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
            .client()
            .send(
                HttpMethod::Get,
                &self.object_path(key),
                &[],
                &[("x-cos-meta-head".to_string(), "true".to_string())],
                None,
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "COS_HEAD_ERROR",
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
            .client()
            .send(HttpMethod::Delete, &self.object_path(key), &[], &[], None)
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "COS_DELETE_ERROR",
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
        let mut query = vec![("list-type".to_string(), "2".to_string())];
        if let Some(prefix) = prefix {
            query.push(("prefix".to_string(), prefix.to_string()));
        }
        if let Some(cursor) = cursor {
            query.push(("continuation-token".to_string(), cursor.to_string()));
        }
        if let Some(limit) = limit {
            query.push(("max-keys".to_string(), limit.to_string()));
        }
        let response = self
            .client()
            .send(HttpMethod::Get, "/", &query, &[], None)
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "COS_LIST_ERROR",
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
            next_cursor: xml_tag(&text, "NextContinuationToken"),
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

/// Tencent Cloud TRTC UserSig token client.
#[derive(Clone)]
pub struct TencentRtcClient {
    sdk_app_id: String,
    sdk_secret_key: String,
}

impl fmt::Debug for TencentRtcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TencentRtcClient")
            .field("sdk_app_id", &self.sdk_app_id)
            .finish_non_exhaustive()
    }
}

impl TencentRtcClient {
    /// Creates a TRTC token client.
    #[must_use]
    pub fn new(sdk_app_id: impl Into<String>, sdk_secret_key: impl Into<String>) -> Self {
        Self {
            sdk_app_id: sdk_app_id.into(),
            sdk_secret_key: sdk_secret_key.into(),
        }
    }
}

impl TencentRtcClient {
    /// Generates a Tencent TRTC UserSig with an explicit issue time and TTL.
    ///
    /// # Errors
    ///
    /// Returns configuration or input errors.
    pub fn generate_user_sig(
        &self,
        user_id: &str,
        issued_at: u64,
        ttl_seconds: u64,
    ) -> Result<(String, u64)> {
        use std::io::Write as _;
        if user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Tencent RTC user id is required".to_string(),
            ));
        }
        let expires_at = issued_at.saturating_add(ttl_seconds);
        let content_to_sign = format!(
            "TLS.identifier:{}\nTLS.sdkappid:{}\nTLS.time:{}\nTLS.expire:{}\n",
            user_id, self.sdk_app_id, issued_at, ttl_seconds
        );
        let mut mac = Hmac::<Sha256>::new_from_slice(self.sdk_secret_key.as_bytes())
            .map_err(|_| Error::Config("invalid Tencent RTC secret key".to_string()))?;
        mac.update(content_to_sign.as_bytes());
        let signature =
            base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());
        let doc = serde_json::json!({
            "TLS.ver": "2.0", "TLS.identifier": user_id, "TLS.sdkappid": self.sdk_app_id.parse::<u64>().unwrap_or_default(),
            "TLS.expire": ttl_seconds, "TLS.time": issued_at, "TLS.sig": signature
        });
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(doc.to_string().as_bytes()).map_err(|_| {
            Error::InvalidResponse("failed to compress Tencent RTC UserSig".to_string())
        })?;
        let compressed = encoder.finish().map_err(|_| {
            Error::InvalidResponse("failed to finish Tencent RTC UserSig compression".to_string())
        })?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(compressed);
        Ok((
            encoded
                .replace('+', "*")
                .replace('/', "-")
                .replace('=', "_"),
            expires_at,
        ))
    }
}

#[async_trait]
impl sdkwork_open_rtc::RtcTokenProvider for TencentRtcClient {
    async fn issue_token(
        &self,
        request: &sdkwork_open_rtc::RtcTokenRequest,
    ) -> Result<sdkwork_open_rtc::RtcToken> {
        use std::io::Write as _;
        if request.channel.trim().is_empty() || request.user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Tencent RTC channel and user id are required".to_string(),
            ));
        }
        let issued_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let expires_at = issued_at.saturating_add(request.ttl_seconds);
        let content_to_sign = format!(
            "TLS.identifier:{}\nTLS.sdkappid:{}\nTLS.time:{}\nTLS.expire:{}\n",
            request.user_id, self.sdk_app_id, issued_at, request.ttl_seconds
        );
        let mut mac = Hmac::<Sha256>::new_from_slice(self.sdk_secret_key.as_bytes())
            .map_err(|_| Error::Config("invalid Tencent RTC secret key".to_string()))?;
        mac.update(content_to_sign.as_bytes());
        let signature =
            base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());
        let doc = serde_json::json!({
            "TLS.ver": "2.0", "TLS.identifier": request.user_id, "TLS.sdkappid": self.sdk_app_id.parse::<u64>().unwrap_or_default(),
            "TLS.expire": request.ttl_seconds, "TLS.time": issued_at, "TLS.sig": signature
        });
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(doc.to_string().as_bytes()).map_err(|_| {
            Error::InvalidResponse("failed to compress Tencent RTC UserSig".to_string())
        })?;
        let compressed = encoder.finish().map_err(|_| {
            Error::InvalidResponse("failed to finish Tencent RTC UserSig compression".to_string())
        })?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(compressed);
        let token = encoded
            .replace('+', "*")
            .replace('/', "-")
            .replace('=', "_");
        Ok(sdkwork_open_rtc::RtcToken {
            token,
            expires_at,
            channel: request.channel.clone(),
            user_id: request.user_id.clone(),
        })
    }
}
/// Tencent Cloud CVM compute client.
#[derive(Clone)]
pub struct CvmClient {
    client: TencentCloudClient,
    region: String,
}

impl CvmClient {
    /// Creates a CVM client for one region.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        credentials: TencentCloudCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        Self {
            client: TencentCloudClient::new(
                "cvm",
                "https://cvm.tencentcloudapi.com",
                Some(region.clone()),
                credentials,
                transport,
            ),
            region,
        }
    }
}

fn cvm_status(status: &str) -> CloudInstanceStatus {
    match status {
        "PENDING" => CloudInstanceStatus::Pending,
        "RUNNING" => CloudInstanceStatus::Running,
        "STOPPING" => CloudInstanceStatus::Stopping,
        "STOPPED" => CloudInstanceStatus::Stopped,
        "TERMINATED" => CloudInstanceStatus::Terminated,
        _ => CloudInstanceStatus::Unknown,
    }
}

#[async_trait]
impl CloudComputeProvider for CvmClient {
    async fn list_instances(&self) -> Result<Vec<CloudInstance>> {
        let value = self
            .client
            .call(
                "DescribeInstances",
                "2017-03-12",
                &serde_json::json!({ "Limit": 100, "Offset": 0 }),
            )
            .await?;
        let instances = value
            .get("InstanceSet")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(instances
            .into_iter()
            .map(|item| CloudInstance {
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
                    .get("Placement")
                    .and_then(|item| item.get("Zone"))
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .or_else(|| Some(self.region.clone())),
                status: cvm_status(
                    item.get("InstanceState")
                        .and_then(Value::as_str)
                        .unwrap_or("UNKNOWN"),
                ),
                public_ip: item
                    .get("PublicIpAddresses")
                    .and_then(Value::as_array)
                    .and_then(|items| items.first())
                    .and_then(Value::as_str)
                    .map(str::to_string),
                private_ip: item
                    .get("PrivateIpAddresses")
                    .and_then(Value::as_array)
                    .and_then(|items| items.first())
                    .and_then(Value::as_str)
                    .map(str::to_string),
                instance_type: item
                    .get("InstanceType")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            })
            .collect())
    }
    async fn start_instance(&self, instance_id: &str) -> Result<CloudInstance> {
        self.client
            .call(
                "StartInstances",
                "2017-03-12",
                &serde_json::json!({ "InstanceIds": [instance_id] }),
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
                "StopInstances",
                "2017-03-12",
                &serde_json::json!({ "InstanceIds": [instance_id] }),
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
    async fn sms_sends_with_tc3_signature() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(
                &serde_json::json!({ "Response": { "SendStatusSet": [{ "SerialNo": "sms-1" }] } }),
            )
            .expect("response");
        let client = TencentSmsClient::new(
            TencentCloudCredentials::new("id", "key"),
            "app-1",
            transport.clone(),
        );
        let message = SmsMessage {
            phone_numbers: vec!["+8613800000000".into()],
            template_code: Some("1001".into()),
            sign_name: Some("SDKWork".into()),
            template_params: BTreeMap::new(),
            content: None,
        };
        let result = client.send_sms(&message).await.expect("send");
        assert_eq!(result.message_id.as_deref(), Some("sms-1"));
        let request = transport.last_request().expect("request");
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "authorization"
                    && value.starts_with("TC3-HMAC-SHA256 "))
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-TC-Action" && value == "SendSms")
        );
    }

    #[tokio::test]
    async fn cos_put_uses_signed_request() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, Vec::new(), "application/xml");
        let client = CosClient::new(
            "ap-guangzhou",
            "bucket-1",
            TencentCloudCredentials::new("id", "key"),
            transport.clone(),
        );
        client
            .put_object("dir/file.txt", b"hello".to_vec(), Some("text/plain"))
            .await
            .expect("put");
        let request = transport.last_request().expect("request");
        assert!(
            request
                .url
                .contains("bucket-1.cos.ap-guangzhou.myqcloud.com/dir/file.txt")
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "authorization"
                    && value.starts_with("TC3-HMAC-SHA256 "))
        );
    }

    #[tokio::test]
    async fn cvm_lists_instances() {
        let transport = Arc::new(MockTransport::new());
        transport.push_json(&serde_json::json!({ "Response": { "InstanceSet": [{ "InstanceId": "ins-1", "InstanceName": "demo", "InstanceState": "RUNNING", "InstanceType": "S5.MEDIUM4", "Placement": { "Zone": "ap-guangzhou-1" }, "PublicIpAddresses": ["1.2.3.4"], "PrivateIpAddresses": ["10.0.0.1"] }] } })).expect("response");
        let client = CvmClient::new(
            "ap-guangzhou",
            TencentCloudCredentials::new("id", "key"),
            transport.clone(),
        );
        let instances = client.list_instances().await.expect("list");
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].status, CloudInstanceStatus::Running);
        assert_eq!(instances[0].public_ip.as_deref(), Some("1.2.3.4"));
    }
}

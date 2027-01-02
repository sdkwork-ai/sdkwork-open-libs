//! AWS open-platform client: SigV4 signing, S3 object storage, SES email, and EC2 query helpers.

#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use hmac::{Hmac, Mac as _};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use sdkwork_open_cloud::{CloudComputeProvider, CloudInstance, CloudInstanceStatus};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult};
use sdkwork_open_storage::{ObjectStorageProvider, StorageObject, StorageObjectList, StoredObject};
use sha2::{Digest as _, Sha256};

/// RFC 3986 unreserved characters for SigV4 encoding.
const AWS_ENCODE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// S3 SigV4 presigned URL helpers.
pub mod s3_presign;
/// Amazon SNS mobile push adapter.
pub mod sns;

pub use sns::{AWS_SNS_PROVIDER_CODE, SnsClient};

/// AWS credentials.
#[derive(Clone)]
pub struct AwsCredentials {
    /// Access key id.
    pub access_key_id: String,
    /// Secret access key.
    pub secret_access_key: String,
    /// Optional STS session token.
    pub session_token: Option<String>,
}

impl fmt::Debug for AwsCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AwsCredentials")
            .field("access_key_id", &self.access_key_id)
            .field("has_session_token", &self.session_token.is_some())
            .finish_non_exhaustive()
    }
}

impl AwsCredentials {
    /// Creates static access-key credentials.
    #[must_use]
    pub fn new(access_key_id: impl Into<String>, secret_access_key: impl Into<String>) -> Self {
        Self {
            access_key_id: access_key_id.into(),
            secret_access_key: secret_access_key.into(),
            session_token: None,
        }
    }
    /// Adds an STS session token.
    #[must_use]
    pub fn with_session_token(mut self, token: impl Into<String>) -> Self {
        self.session_token = Some(token.into());
        self
    }
}

fn percent(value: &str) -> String {
    utf8_percent_encode(value, AWS_ENCODE).to_string()
}

fn encode_path(path: &str) -> String {
    path.split('/').map(percent).collect::<Vec<_>>().join("/")
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = match Hmac::<Sha256>::new_from_slice(key) {
        Ok(mac) => mac,
        Err(_) => return Vec::new(),
    };
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// AWS SigV4 signer.
#[derive(Clone, Debug)]
pub struct AwsSigV4 {
    service: String,
    region: String,
}

impl AwsSigV4 {
    /// Creates a signer for a service and region.
    #[must_use]
    pub fn new(service: impl Into<String>, region: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            region: region.into(),
        }
    }

    /// Signs a request and returns the headers to attach.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn sign(
        &self,
        method: &str,
        host: &str,
        canonical_uri: &str,
        query: &BTreeMap<String, String>,
        headers: &BTreeMap<String, String>,
        body: &[u8],
        credentials: &AwsCredentials,
    ) -> BTreeMap<String, String> {
        let now = Utc::now();
        let date = now.format("%Y%m%d").to_string();
        let timestamp = now.format("%Y%m%dT%H%M%SZ").to_string();
        let payload_hash = hex::encode(Sha256::digest(body));
        let mut signed_headers = BTreeMap::new();
        signed_headers.insert("host".to_string(), host.to_string());
        signed_headers.insert("x-amz-content-sha256".to_string(), payload_hash.clone());
        signed_headers.insert("x-amz-date".to_string(), timestamp.clone());
        if let Some(token) = &credentials.session_token {
            signed_headers.insert("x-amz-security-token".to_string(), token.clone());
        }
        for (name, value) in headers {
            signed_headers.insert(name.to_ascii_lowercase(), value.trim().to_string());
        }
        let canonical_headers = signed_headers
            .iter()
            .map(|(name, value)| format!("{name}:{value}\n"))
            .collect::<String>();
        let signed_header_names = signed_headers.keys().cloned().collect::<Vec<_>>().join(";");
        let canonical_query = query
            .iter()
            .map(|(key, value)| format!("{}={}", percent(key), percent(value)))
            .collect::<Vec<_>>()
            .join("&");
        let canonical_request = format!(
            "{method}\n{canonical_uri}\n{canonical_query}\n{canonical_headers}\n{signed_header_names}\n{payload_hash}"
        );
        let scope = format!("{date}/{}/{}/aws4_request", self.region, self.service);
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{timestamp}\n{scope}\n{}",
            hex::encode(Sha256::digest(canonical_request.as_bytes()))
        );
        let k_date = hmac_sha256(
            format!("AWS4{}", credentials.secret_access_key).as_bytes(),
            date.as_bytes(),
        );
        let k_region = hmac_sha256(&k_date, self.region.as_bytes());
        let k_service = hmac_sha256(&k_region, self.service.as_bytes());
        let k_signing = hmac_sha256(&k_service, b"aws4_request");
        let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));
        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_header_names}, Signature={signature}",
            credentials.access_key_id
        );
        signed_headers.insert("authorization".to_string(), authorization);
        signed_headers
    }
}

/// Signed AWS client for one service and region.
#[derive(Clone)]
pub struct AwsClient {
    service: String,
    region: String,
    endpoint: String,
    credentials: AwsCredentials,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for AwsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AwsClient")
            .field("service", &self.service)
            .field("region", &self.region)
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

impl AwsClient {
    /// Creates a client; the endpoint overrides the default regional AWS host.
    #[must_use]
    pub fn new(
        service: impl Into<String>,
        region: impl Into<String>,
        endpoint: impl Into<String>,
        credentials: AwsCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let service = service.into();
        let region = region.into();
        let endpoint = endpoint.into();
        Self {
            service,
            region,
            endpoint,
            credentials,
            transport,
        }
    }

    /// Sends a signed request.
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
        let base = self.endpoint.trim_end_matches('/');
        let host = url::Url::parse(base)
            .map_err(|error| Error::InvalidInput(error.to_string()))?
            .host_str()
            .unwrap_or_default()
            .to_string();
        let mut query_map = BTreeMap::new();
        for (key, value) in query {
            query_map.insert(key.clone(), value.clone());
        }
        let query_string = query_map
            .iter()
            .map(|(key, value)| format!("{}={}", percent(key), percent(value)))
            .collect::<Vec<_>>()
            .join("&");
        let url = if query_string.is_empty() {
            format!("{base}{path}")
        } else {
            format!("{base}{path}?{query_string}")
        };
        let mut header_map = BTreeMap::new();
        for (name, value) in headers {
            header_map.insert(name.clone(), value.clone());
        }
        let signed = AwsSigV4::new(&self.service, &self.region).sign(
            method.as_str(),
            &host,
            &encode_path(path),
            &query_map,
            &header_map,
            body.as_deref().unwrap_or(&[]),
            &self.credentials,
        );
        let mut request = HttpRequest::new(method, url);
        for (name, value) in signed {
            request = request.header(name, value);
        }
        if let Some(body) = body {
            request = request.raw_body(
                body,
                header_map
                    .get("content-type")
                    .map(String::as_str)
                    .unwrap_or("application/octet-stream"),
            );
        }
        self.transport.send(request).await
    }
}

/// S3 object storage client.
#[derive(Clone, Debug)]
pub struct S3Client {
    client: AwsClient,
    bucket: String,
}

impl S3Client {
    /// Creates an S3 client for one bucket.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        bucket: impl Into<String>,
        credentials: AwsCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        let endpoint = format!("https://s3.{region}.amazonaws.com");
        Self {
            client: AwsClient::new("s3", region, endpoint, credentials, transport),
            bucket: bucket.into(),
        }
    }
    /// Creates an S3-compatible client with an explicit endpoint (MinIO, local test, gateway).
    #[must_use]
    pub fn with_endpoint(
        region: impl Into<String>,
        bucket: impl Into<String>,
        endpoint: impl Into<String>,
        credentials: AwsCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            client: AwsClient::new("s3", region, endpoint, credentials, transport),
            bucket: bucket.into(),
        }
    }
    fn object_path(&self, key: &str) -> String {
        format!("/{}/{}", self.bucket, key.trim_start_matches('/'))
    }
}

#[async_trait]
impl ObjectStorageProvider for S3Client {
    async fn put_object(
        &self,
        key: &str,
        body: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<StorageObject> {
        let headers = vec![(
            "content-type".to_string(),
            content_type
                .unwrap_or("application/octet-stream")
                .to_string(),
        )];
        let response = self
            .client
            .send(
                HttpMethod::Put,
                &self.object_path(key),
                &[],
                &headers,
                Some(body),
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "S3_PUT_ERROR",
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
            .client
            .send(HttpMethod::Get, &self.object_path(key), &[], &[], None)
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "S3_GET_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(StoredObject {
            metadata: storage_metadata(key, &response),
            body: response.body.clone(),
        })
    }
    async fn head_object(&self, key: &str) -> Result<StorageObject> {
        let response = self
            .client
            .send(
                HttpMethod::Get,
                &self.object_path(key),
                &[],
                &[("x-amz-meta-head".to_string(), "true".to_string())],
                None,
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "S3_HEAD_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(storage_metadata(key, &response))
    }
    async fn delete_object(&self, key: &str) -> Result<()> {
        let response = self
            .client
            .send(HttpMethod::Delete, &self.object_path(key), &[], &[], None)
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "S3_DELETE_ERROR",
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
            .client
            .send(
                HttpMethod::Get,
                &format!("/{}", self.bucket),
                &query,
                &[],
                None,
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "S3_LIST_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let text = response.text_lossy();
        let mut objects = Vec::new();
        for block in text.split("<Contents>").skip(1) {
            let object = block.split("</Contents>").next().unwrap_or_default();
            let key = xml_tag(object, "Key").unwrap_or_default();
            if key.is_empty() {
                continue;
            }
            objects.push(StorageObject {
                key,
                size: xml_tag(object, "Size").and_then(|value| value.parse().ok()),
                etag: xml_tag(object, "ETag"),
                content_type: None,
                last_modified: xml_tag(object, "LastModified"),
            });
        }
        let next_cursor = xml_tag(&text, "NextContinuationToken");
        Ok(StorageObjectList {
            objects,
            next_cursor,
        })
    }
}

fn storage_metadata(key: &str, response: &sdkwork_open_core::HttpResponse) -> StorageObject {
    StorageObject {
        key: key.to_string(),
        size: response
            .header("content-length")
            .and_then(|value| value.parse().ok()),
        etag: response.header("etag").map(str::to_string),
        content_type: response.header("content-type").map(str::to_string),
        last_modified: response.header("last-modified").map(str::to_string),
    }
}

fn xml_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    Some(text[start..end].to_string())
}

/// SES email client (SES v2 API).
#[derive(Clone, Debug)]
pub struct SesClient {
    client: AwsClient,
}

impl SesClient {
    /// Creates an SES client for one region.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        credentials: AwsCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        let endpoint = format!("https://email.{region}.amazonaws.com");
        Self {
            client: AwsClient::new("ses", region, endpoint, credentials, transport),
        }
    }
}

#[async_trait]
impl EmailSender for SesClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let content = if let Some(html) = &message.html {
            serde_json::json!({ "Body": { "Html": { "Charset": "UTF-8", "Data": html } } })
        } else if let Some(text) = &message.text {
            serde_json::json!({ "Body": { "Text": { "Charset": "UTF-8", "Data": text } } })
        } else {
            serde_json::json!({ "Body": { "Text": { "Charset": "UTF-8", "Data": "" } } })
        };
        let body = serde_json::json!({
            "FromEmailAddress": message.from,
            "Destination": { "ToAddresses": message.to, "CcAddresses": message.cc, "BccAddresses": message.bcc },
            "ReplyToAddresses": message.reply_to.clone().map(|value| vec![value]).unwrap_or_default(),
            "Content": { "Simple": { "Subject": { "Charset": "UTF-8", "Data": message.subject }, "Body": content["Body"] } }
        });
        let response = self
            .client
            .send(
                HttpMethod::Post,
                "/v2/email/outbound-emails",
                &[],
                &[("content-type".to_string(), "application/json".to_string())],
                Some(serde_json::to_vec(&body)?),
            )
            .await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "SES_HTTP_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let value: serde_json::Value =
            serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
        Ok(MessageSendResult {
            message_id: value
                .get("MessageId")
                .and_then(|item| item.as_str())
                .map(str::to_string),
            accepted: true,
            accepted_count: message.to.len() as u32,
        })
    }
}

/// EC2 compute client (Query API foundation).
#[derive(Clone, Debug)]
pub struct Ec2Client {
    client: AwsClient,
}

impl Ec2Client {
    /// Creates an EC2 client for one region.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        credentials: AwsCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        let endpoint = format!("https://ec2.{region}.amazonaws.com");
        Self {
            client: AwsClient::new("ec2", region, endpoint, credentials, transport),
        }
    }
    async fn query(&self, action: &str, extra: &[(&str, &str)]) -> Result<String> {
        let mut body = format!("Action={action}&Version=2016-11-15");
        for (key, value) in extra {
            body.push_str(&format!("&{}={}", percent(key), percent(value)));
        }
        let response = self
            .client
            .send(
                HttpMethod::Post,
                "/",
                &[],
                &[(
                    "content-type".to_string(),
                    "application/x-www-form-urlencoded".to_string(),
                )],
                Some(body.into_bytes()),
            )
            .await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "EC2_HTTP_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(text)
    }
}

#[async_trait]
impl CloudComputeProvider for Ec2Client {
    async fn list_instances(&self) -> Result<Vec<CloudInstance>> {
        let text = self.query("DescribeInstances", &[]).await?;
        let mut instances = Vec::new();
        for block in text.split("<item>").skip(1) {
            let item = block.split("</item>").next().unwrap_or_default();
            let Some(id) = xml_tag(item, "instanceId") else {
                continue;
            };
            let state_name = xml_tag(item, "name").unwrap_or_default();
            let status = match state_name.as_str() {
                "pending" => CloudInstanceStatus::Pending,
                "running" => CloudInstanceStatus::Running,
                "stopping" => CloudInstanceStatus::Stopping,
                "stopped" => CloudInstanceStatus::Stopped,
                "terminated" | "shutting-down" => CloudInstanceStatus::Terminated,
                _ => CloudInstanceStatus::Unknown,
            };
            instances.push(CloudInstance {
                id,
                name: None,
                region: Some(self.client.region.clone()),
                status,
                public_ip: xml_tag(item, "ipAddress"),
                private_ip: xml_tag(item, "privateIpAddress"),
                instance_type: xml_tag(item, "instanceType"),
            });
        }
        Ok(instances)
    }
    async fn start_instance(&self, instance_id: &str) -> Result<CloudInstance> {
        self.query("StartInstances", &[("InstanceId.1", instance_id)])
            .await?;
        Ok(CloudInstance {
            id: instance_id.to_string(),
            status: CloudInstanceStatus::Pending,
            region: Some(self.client.region.clone()),
            ..CloudInstance::default()
        })
    }
    async fn stop_instance(&self, instance_id: &str) -> Result<CloudInstance> {
        self.query("StopInstances", &[("InstanceId.1", instance_id)])
            .await?;
        Ok(CloudInstance {
            id: instance_id.to_string(),
            status: CloudInstanceStatus::Stopping,
            region: Some(self.client.region.clone()),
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
    async fn s3_put_signs_the_request() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, Vec::new(), "application/xml");
        let client = S3Client::new(
            "us-east-1",
            "bucket",
            AwsCredentials::new("AKIA", "SECRET"),
            transport.clone(),
        );
        client
            .put_object("dir/file.txt", b"hello".to_vec(), Some("text/plain"))
            .await
            .expect("put");
        let request = transport.last_request().expect("request");
        assert!(request.url.contains("/bucket/dir/file.txt"));
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "authorization"
                    && value.starts_with("AWS4-HMAC-SHA256 "))
        );
    }

    #[tokio::test]
    async fn ses_sends_email() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "MessageId": "ses-1" }))
            .expect("response");
        let client = SesClient::new(
            "us-east-1",
            AwsCredentials::new("AKIA", "SECRET"),
            transport.clone(),
        );
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: vec!["b@example.com".into()],
            subject: "Hi".into(),
            text: Some("Body".into()),
            template_data: BTreeMap::new(),
            ..EmailMessage::default()
        };
        let result = client.send_email(&message).await.expect("send");
        assert_eq!(result.message_id.as_deref(), Some("ses-1"));
    }

    #[tokio::test]
    async fn ec2_lists_instances() {
        let transport = Arc::new(MockTransport::new());
        let xml = "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-1</instanceId><instanceState><name>running</name></instanceState><ipAddress>1.2.3.4</ipAddress><privateIpAddress>10.0.0.1</privateIpAddress><instanceType>t3.micro</instanceType></item></instancesSet></item></reservationSet></DescribeInstancesResponse>";
        transport.push_response(200, xml.as_bytes().to_vec(), "text/xml");
        let client = Ec2Client::new(
            "us-east-1",
            AwsCredentials::new("AKIA", "SECRET"),
            transport.clone(),
        );
        let instances = client.list_instances().await.expect("list");
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].id, "i-1");
        assert_eq!(instances[0].status, CloudInstanceStatus::Running);
    }

    #[test]
    fn sigv4_headers_have_the_expected_shape() {
        let credentials = AwsCredentials::new("AKIA", "SECRET");
        let headers = AwsSigV4::new("s3", "us-east-1").sign(
            "GET",
            "example.amazonaws.com",
            "/",
            &BTreeMap::new(),
            &BTreeMap::new(),
            b"",
            &credentials,
        );
        assert!(
            headers
                .get("authorization")
                .expect("auth")
                .contains("Credential=AKIA/")
        );
        assert!(headers.contains_key("x-amz-date"));
    }
}

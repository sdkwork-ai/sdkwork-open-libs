//! Microsoft Azure open-platform client: Entra ID client credentials, ARM compute, Blob storage, and Graph mail.

#![warn(missing_docs)]

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use sdkwork_open_cloud::{CloudComputeProvider, CloudInstance, CloudInstanceStatus};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult};
use sdkwork_open_storage::{ObjectStorageProvider, StorageObject, StorageObjectList, StoredObject};
use serde_json::Value;

/// Microsoft Entra ID application credentials.
#[derive(Clone)]
pub struct AzureCredentials {
    /// Directory (tenant) id.
    pub tenant_id: String,
    /// Application (client) id.
    pub client_id: String,
    /// Client secret.
    pub client_secret: String,
}

impl fmt::Debug for AzureCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AzureCredentials")
            .field("tenant_id", &self.tenant_id)
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl AzureCredentials {
    /// Creates client-secret credentials.
    #[must_use]
    pub fn new(
        tenant_id: impl Into<String>,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            client_id: client_id.into(),
            client_secret: client_secret.into(),
        }
    }
}

/// Client-credential token broker with a bounded in-memory cache.
#[derive(Clone)]
pub struct AzureTokenClient {
    credentials: AzureCredentials,
    authority_host: String,
    transport: Arc<dyn HttpTransport>,
    cache: Arc<Mutex<Option<CachedToken>>>,
}

#[derive(Clone)]
struct CachedToken {
    scope: String,
    token: String,
    expires_at: Instant,
}

impl fmt::Debug for AzureTokenClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AzureTokenClient")
            .field("authority_host", &self.authority_host)
            .finish_non_exhaustive()
    }
}

impl AzureTokenClient {
    /// Creates a token client for the public cloud authority.
    #[must_use]
    pub fn new(credentials: AzureCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            authority_host: "https://login.microsoftonline.com".to_string(),
            transport,
            cache: Arc::new(Mutex::new(None)),
        }
    }
    /// Replaces the authority host (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_authority_host(mut self, host: impl Into<String>) -> Self {
        self.authority_host = host.into().trim_end_matches('/').to_string();
        self
    }
    /// Returns a cached or freshly acquired access token for one scope.
    ///
    /// # Errors
    ///
    /// Returns transport or provider token errors.
    pub async fn access_token(&self, scope: &str) -> Result<String> {
        if let Ok(mut guard) = self.cache.lock() {
            if let Some(cached) = guard.as_ref() {
                if cached.scope == scope && cached.expires_at > Instant::now() {
                    return Ok(cached.token.clone());
                }
            }
            *guard = None;
        }
        let url = format!(
            "{}/{}/oauth2/v2.0/token",
            self.authority_host, self.credentials.tenant_id
        );
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", &self.credentials.client_id)
            .append_pair("client_secret", &self.credentials.client_secret)
            .append_pair("grant_type", "client_credentials")
            .append_pair("scope", scope)
            .finish();
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Post, url)
                    .header("Accept", "application/json")
                    .raw_body(form.into_bytes(), "application/x-www-form-urlencoded"),
            )
            .await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_TOKEN_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let value: Value = serde_json::from_str(&text).map_err(Error::from)?;
        let token = value
            .get("access_token")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                Error::InvalidResponse("Azure token response is missing access_token".to_string())
            })?
            .to_string();
        let expires_in = value
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(3600);
        if let Ok(mut guard) = self.cache.lock() {
            *guard = Some(CachedToken {
                scope: scope.to_string(),
                token: token.clone(),
                expires_at: Instant::now() + Duration::from_secs(expires_in.saturating_sub(60)),
            });
        }
        Ok(token)
    }
}

#[allow(clippy::too_many_arguments)]
async fn azure_request(
    token_client: &AzureTokenClient,
    transport: &Arc<dyn HttpTransport>,
    scope: &str,
    method: HttpMethod,
    url: &str,
    headers: &[(String, String)],
    body: Option<Vec<u8>>,
    content_type: &str,
) -> Result<sdkwork_open_core::HttpResponse> {
    let token = token_client.access_token(scope).await?;
    let mut request = HttpRequest::new(method, url)
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/json");
    for (name, value) in headers {
        request = request.header(name, value);
    }
    if let Some(body) = body {
        request = request.raw_body(body, content_type);
    }
    transport.send(request).await
}

/// Azure Blob Storage client using Entra ID tokens.
#[derive(Clone)]
pub struct AzureBlobClient {
    container: String,
    endpoint: String,
    token_client: AzureTokenClient,
    transport: Arc<dyn HttpTransport>,
}

impl AzureBlobClient {
    /// Creates a Blob client for one account and container.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        container: impl Into<String>,
        token_client: AzureTokenClient,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let account = account.into();
        let endpoint = format!("https://{account}.blob.core.windows.net");
        let _ = account;
        Self {
            container: container.into(),
            endpoint,
            token_client,
            transport,
        }
    }
    /// Creates a Blob client with an explicit endpoint.
    #[must_use]
    pub fn with_endpoint(
        account: impl Into<String>,
        container: impl Into<String>,
        endpoint: impl Into<String>,
        token_client: AzureTokenClient,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let _ = account;
        Self {
            container: container.into(),
            endpoint: endpoint.into().trim_end_matches('/').to_string(),
            token_client,
            transport,
        }
    }
    fn path(&self, key: &str) -> String {
        format!("/{}/{}", self.container, key.trim_start_matches('/'))
    }
    fn headers(&self) -> Vec<(String, String)> {
        vec![
            ("x-ms-version".to_string(), "2023-11-03".to_string()),
            ("x-ms-blob-type".to_string(), "BlockBlob".to_string()),
        ]
    }
    async fn send(
        &self,
        method: HttpMethod,
        key: &str,
        query: &[(String, String)],
        extra: &[(String, String)],
        body: Option<Vec<u8>>,
        content_type: &str,
    ) -> Result<sdkwork_open_core::HttpResponse> {
        let query_string = query
            .iter()
            .map(|(name, value)| format!("{}={}", name, value))
            .collect::<Vec<_>>()
            .join("&");
        let path = self.path(key);
        let url = if query_string.is_empty() {
            format!("{}{}", self.endpoint, path)
        } else {
            format!("{}{}?{}", self.endpoint, path, query_string)
        };
        let mut headers = self.headers();
        headers.extend_from_slice(extra);
        azure_request(
            &self.token_client,
            &self.transport,
            "https://storage.azure.com/.default",
            method,
            &url,
            &headers,
            body,
            content_type,
        )
        .await
    }
}

#[async_trait]
impl ObjectStorageProvider for AzureBlobClient {
    async fn put_object(
        &self,
        key: &str,
        body: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<StorageObject> {
        let content_type = content_type.unwrap_or("application/octet-stream");
        let response = self
            .send(
                HttpMethod::Put,
                key,
                &[],
                &[("content-type".to_string(), content_type.to_string())],
                Some(body),
                content_type,
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_BLOB_PUT_ERROR",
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
            content_type: Some(content_type.to_string()),
            last_modified: response.header("last-modified").map(str::to_string),
        })
    }
    async fn get_object(&self, key: &str) -> Result<StoredObject> {
        let response = self
            .send(
                HttpMethod::Get,
                key,
                &[],
                &[],
                None,
                "application/octet-stream",
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_BLOB_GET_ERROR",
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
                &[("x-ms-meta-head".to_string(), "true".to_string())],
                None,
                "application/octet-stream",
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_BLOB_HEAD_ERROR",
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
            .send(
                HttpMethod::Delete,
                key,
                &[],
                &[],
                None,
                "application/octet-stream",
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_BLOB_DELETE_ERROR",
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
        let mut query = vec![
            ("restype".to_string(), "container".to_string()),
            ("comp".to_string(), "list".to_string()),
        ];
        if let Some(prefix) = prefix {
            query.push(("prefix".to_string(), prefix.to_string()));
        }
        if let Some(cursor) = cursor {
            query.push(("marker".to_string(), cursor.to_string()));
        }
        if let Some(limit) = limit {
            query.push(("maxresults".to_string(), limit.to_string()));
        }
        let response = self
            .send(
                HttpMethod::Get,
                "",
                &query,
                &[],
                None,
                "application/octet-stream",
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_BLOB_LIST_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let text = response.text_lossy();
        let mut objects = Vec::new();
        for block in text.split("<Blob>").skip(1) {
            let item = block.split("</Blob>").next().unwrap_or_default();
            let key = xml_tag(item, "Name").unwrap_or_default();
            if key.is_empty() {
                continue;
            }
            objects.push(StorageObject {
                key,
                size: xml_tag(item, "Content-Length").and_then(|value| value.parse().ok()),
                etag: xml_tag(item, "Etag"),
                content_type: xml_tag(item, "Content-Type"),
                last_modified: xml_tag(item, "Last-Modified"),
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

/// Microsoft Graph sendMail client.
#[derive(Clone)]
pub struct AzureGraphMailClient {
    token_client: AzureTokenClient,
    transport: Arc<dyn HttpTransport>,
    graph_base: String,
}

impl AzureGraphMailClient {
    /// Creates a Graph mail client.
    #[must_use]
    pub fn new(token_client: AzureTokenClient, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            token_client,
            transport,
            graph_base: "https://graph.microsoft.com/v1.0".to_string(),
        }
    }
    /// Replaces the Graph base URL.
    #[must_use]
    pub fn with_graph_base(mut self, base: impl Into<String>) -> Self {
        self.graph_base = base.into().trim_end_matches('/').to_string();
        self
    }
}

#[async_trait]
impl EmailSender for AzureGraphMailClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let recipients = |addresses: &[String]| {
            addresses
                .iter()
                .map(|address| serde_json::json!({ "emailAddress": { "address": address } }))
                .collect::<Vec<_>>()
        };
        let content_type = if message.html.is_some() {
            "HTML"
        } else {
            "Text"
        };
        let content = message
            .html
            .clone()
            .or_else(|| message.text.clone())
            .unwrap_or_default();
        let mut body_message = serde_json::json!({
            "subject": message.subject,
            "body": { "contentType": content_type, "content": content },
            "toRecipients": recipients(&message.to),
            "ccRecipients": recipients(&message.cc),
            "bccRecipients": recipients(&message.bcc)
        });
        if let Some(reply_to) = &message.reply_to {
            body_message["replyTo"] = serde_json::json!(recipients(std::slice::from_ref(reply_to)));
        }
        let payload = serde_json::json!({ "message": body_message, "saveToSentItems": true });
        let url = format!("{}/users/{}/sendMail", self.graph_base, message.from);
        let response = azure_request(
            &self.token_client,
            &self.transport,
            "https://graph.microsoft.com/.default",
            HttpMethod::Post,
            &url,
            &[("content-type".to_string(), "application/json".to_string())],
            Some(serde_json::to_vec(&payload)?),
            "application/json",
        )
        .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_GRAPH_MAIL_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(MessageSendResult {
            message_id: None,
            accepted: true,
            accepted_count: message.to.len() as u32,
        })
    }
}

/// Azure Resource Manager virtual machine client.
#[derive(Clone)]
pub struct AzureVmClient {
    subscription_id: String,
    resource_group: String,
    token_client: AzureTokenClient,
    transport: Arc<dyn HttpTransport>,
    management_base: String,
}

impl AzureVmClient {
    /// Creates an ARM VM client.
    #[must_use]
    pub fn new(
        subscription_id: impl Into<String>,
        resource_group: impl Into<String>,
        token_client: AzureTokenClient,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            subscription_id: subscription_id.into(),
            resource_group: resource_group.into(),
            token_client,
            transport,
            management_base: "https://management.azure.com".to_string(),
        }
    }
    fn base(&self) -> String {
        format!(
            "{}/subscriptions/{}/resourceGroups/{}/providers/Microsoft.Compute/virtualMachines",
            self.management_base, self.subscription_id, self.resource_group
        )
    }
    async fn request(
        &self,
        method: HttpMethod,
        url: &str,
    ) -> Result<sdkwork_open_core::HttpResponse> {
        azure_request(
            &self.token_client,
            &self.transport,
            "https://management.azure.com/.default",
            method,
            url,
            &[],
            None,
            "application/json",
        )
        .await
    }
}

#[async_trait]
impl CloudComputeProvider for AzureVmClient {
    async fn list_instances(&self) -> Result<Vec<CloudInstance>> {
        let url = format!("{}?api-version=2024-07-01", self.base());
        let response = self.request(HttpMethod::Get, &url).await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_VM_LIST_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let value: Value = serde_json::from_str(&text).map_err(Error::from)?;
        let items = value
            .get("value")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(items
            .into_iter()
            .filter_map(|item| {
                item.get("name")
                    .and_then(Value::as_str)
                    .map(|name| CloudInstance {
                        id: item
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or(name)
                            .to_string(),
                        name: Some(name.to_string()),
                        region: item
                            .get("location")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        status: CloudInstanceStatus::Unknown,
                        public_ip: None,
                        private_ip: None,
                        instance_type: item
                            .get("properties")
                            .and_then(|props| props.get("hardwareProfile"))
                            .and_then(|profile| profile.get("vmSize"))
                            .and_then(Value::as_str)
                            .map(str::to_string),
                    })
            })
            .collect())
    }
    async fn start_instance(&self, instance_id: &str) -> Result<CloudInstance> {
        let name = instance_id.rsplit('/').next().unwrap_or(instance_id);
        let response = self
            .request(
                HttpMethod::Post,
                &format!("{}/{}/start?api-version=2024-07-01", self.base(), name),
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_VM_START_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(CloudInstance {
            id: instance_id.to_string(),
            name: Some(name.to_string()),
            status: CloudInstanceStatus::Pending,
            ..CloudInstance::default()
        })
    }
    async fn stop_instance(&self, instance_id: &str) -> Result<CloudInstance> {
        let name = instance_id.rsplit('/').next().unwrap_or(instance_id);
        let response = self
            .request(
                HttpMethod::Post,
                &format!("{}/{}/deallocate?api-version=2024-07-01", self.base(), name),
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "AZURE_VM_STOP_ERROR",
                response.text_lossy().chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(CloudInstance {
            id: instance_id.to_string(),
            name: Some(name.to_string()),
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
    async fn blob_put_uses_bearer_and_metadata_headers() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "access_token": "token-1", "expires_in": 3600 }))
            .expect("token");
        transport.push_response(201, Vec::new(), "application/xml");
        let token_client = AzureTokenClient::new(
            AzureCredentials::new("tenant", "client", "secret"),
            transport.clone(),
        );
        let client = AzureBlobClient::new("account", "container", token_client, transport.clone());
        client
            .put_object("dir/a.txt", b"hello".to_vec(), Some("text/plain"))
            .await
            .expect("put");
        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert!(requests[1].url.contains("/container/dir/a.txt"));
        assert!(
            requests[1]
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer token-1")
        );
    }

    #[tokio::test]
    async fn graph_sends_mail() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "access_token": "token-1", "expires_in": 3600 }))
            .expect("token");
        transport.push_response(202, Vec::new(), "application/json");
        let token_client = AzureTokenClient::new(
            AzureCredentials::new("tenant", "client", "secret"),
            transport.clone(),
        );
        let client = AzureGraphMailClient::new(token_client, transport.clone());
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: vec!["b@example.com".into()],
            subject: "Hi".into(),
            text: Some("Body".into()),
            template_data: BTreeMap::new(),
            ..EmailMessage::default()
        };
        let result = client.send_email(&message).await.expect("send");
        assert!(result.accepted);
        assert!(
            transport
                .last_request()
                .expect("request")
                .url
                .contains("/users/a@example.com/sendMail")
        );
    }
}

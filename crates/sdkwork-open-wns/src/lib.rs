//! Windows Push Notification Services (WNS) server client.
//!
//! Exchanges Windows Store package credentials for an OAuth access token and
//! sends XML toast notifications to WNS channel URIs.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushProvider, PushSendRequest};
use serde_json::{Value, json};
use tokio::sync::Mutex;
use url::Url;

/// Stable provider code for WNS.
pub const WNS_PROVIDER_CODE: &str = "wns";
/// Windows Live OAuth token endpoint used by WNS.
pub const WNS_TOKEN_URL: &str = "https://login.live.com/accesstoken.srf";
const WNS_SCOPE: &str = "notify.windows.com";

/// Windows Store application credentials for WNS.
#[derive(Clone)]
pub struct WnsCredentials {
    /// Windows Store package SID (OAuth client id).
    pub package_sid: String,
    /// Windows Store client secret.
    pub client_secret: String,
}

impl fmt::Debug for WnsCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WnsCredentials")
            .field("package_sid", &self.package_sid)
            .finish_non_exhaustive()
    }
}

impl WnsCredentials {
    /// Creates WNS credentials.
    #[must_use]
    pub fn new(package_sid: impl Into<String>, client_secret: impl Into<String>) -> Self {
        Self {
            package_sid: package_sid.into(),
            client_secret: client_secret.into(),
        }
    }
}

#[derive(Clone)]
struct CachedToken {
    value: String,
    expires_at: Instant,
}

/// WNS provider client.
pub struct WnsClient {
    credentials: WnsCredentials,
    token_url: String,
    transport: Arc<dyn HttpTransport>,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for WnsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WnsClient")
            .field("token_url", &self.token_url)
            .finish_non_exhaustive()
    }
}

impl WnsClient {
    /// Creates a WNS client.
    #[must_use]
    pub fn new(credentials: WnsCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            token_url: WNS_TOKEN_URL.to_string(),
            transport,
            token_cache: Mutex::new(None),
        }
    }

    /// Overrides the OAuth token URL.
    #[must_use]
    pub fn with_token_url(mut self, token_url: impl Into<String>) -> Self {
        self.token_url = token_url.into();
        self
    }

    async fn access_token(&self) -> Result<String> {
        let mut guard = self.token_cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.expires_at > Instant::now() + Duration::from_secs(120) {
                return Ok(cached.value.clone());
            }
        }
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "client_credentials")
            .append_pair("client_id", &self.credentials.package_sid)
            .append_pair("client_secret", &self.credentials.client_secret)
            .append_pair("scope", WNS_SCOPE)
            .finish();
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Post, &self.token_url)
                    .header("Accept", "application/json")
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .raw_body(form.into_bytes(), "application/x-www-form-urlencoded"),
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "WNS token response is not JSON: {}",
                text.chars().take(160).collect::<String>()
            ))
        })?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                value
                    .get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("WNS_TOKEN_ERROR"),
                value
                    .get("error_description")
                    .and_then(Value::as_str)
                    .unwrap_or("WNS token request failed"),
                Some(response.status),
            ));
        }
        let token = value
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                Error::InvalidResponse("WNS token response is missing access_token".to_string())
            })?;
        let lifetime = value
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(3600)
            .max(120);
        *guard = Some(CachedToken {
            value: token.to_string(),
            expires_at: Instant::now() + Duration::from_secs(lifetime),
        });
        Ok(token.to_string())
    }

    fn validate_channel_uri(channel_uri: &str) -> Result<Url> {
        let url = Url::parse(channel_uri)
            .map_err(|error| Error::InvalidInput(format!("invalid WNS channel URI: {error}")))?;
        if url.scheme() != "https" {
            return Err(Error::InvalidInput(
                "WNS channel URI must use HTTPS".to_string(),
            ));
        }
        let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
        if host != "notify.windows.com" && !host.ends_with(".notify.windows.com") {
            return Err(Error::InvalidInput(
                "WNS channel URI must be hosted under notify.windows.com".to_string(),
            ));
        }
        Ok(url)
    }

    fn build_toast_xml(request: &PushSendRequest) -> String {
        let notification = &request.notification;
        let title = xml_escape(notification.title.as_deref().unwrap_or(""));
        let body = xml_escape(notification.body.as_deref().unwrap_or(""));
        let launch = xml_escape(notification.click_action.as_deref().unwrap_or(""));
        let mut xml = String::from("<toast");
        if !launch.is_empty() {
            xml.push_str(&format!(" launch=\"{launch}\""));
        }
        xml.push('>');
        if !title.is_empty() {
            xml.push_str(&format!(
                "<visual><binding template=\"ToastGeneric\"><text>{title}</text><text>{body}</text></binding></visual>"
            ));
        } else {
            xml.push_str(&format!(
                "<visual><binding template=\"ToastGeneric\"><text>{body}</text></binding></visual>"
            ));
        }
        if !notification.data.is_empty() {
            xml.push_str(&format!(
                "<actions><action content=\"{}\" arguments=\"sdkwork-data\"/></actions>",
                xml_escape(&json!(notification.data).to_string())
            ));
        }
        xml.push_str("</toast>");
        xml
    }
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[async_trait]
impl PushProvider for WnsClient {
    fn provider_code(&self) -> &'static str {
        WNS_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        let channel = match Self::validate_channel_uri(request.target.token.trim()) {
            Ok(url) => url,
            Err(error) => {
                return Ok(PushDeliveryResult::rejected(
                    "INVALID_CHANNEL_URI",
                    error.to_string(),
                    false,
                    true,
                ));
            }
        };
        let token = self.access_token().await?;
        let xml = Self::build_toast_xml(request);
        let mut builder = HttpRequest::new(HttpMethod::Post, channel.as_str())
            .header("Authorization", format!("Bearer {token}"))
            .header("X-WNS-Type", "wns/toast")
            .header("Content-Type", "text/xml")
            .header("X-WNS-RequestForStatus", "true");
        if let Some(ttl) = request.notification.ttl_seconds {
            builder = builder.header("X-WNS-TTL", ttl.to_string());
        }
        if let Some(collapse) = &request.notification.collapse_key {
            builder = builder.header("X-WNS-Tag", collapse.chars().take(16).collect::<String>());
        }
        let response = self
            .transport
            .send(builder.raw_body(xml.into_bytes(), "text/xml"))
            .await?;
        if (200..300).contains(&response.status) {
            let provider_message_id = response
                .header("x-wns-message-id")
                .or_else(|| response.header("x-wns-notificationstatus"))
                .map(str::to_owned);
            return Ok(PushDeliveryResult::accepted(provider_message_id));
        }
        let text = response.text_lossy();
        let token_invalid = matches!(response.status, 404 | 410);
        let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504);
        Ok(PushDeliveryResult::rejected(
            format!("WNS_HTTP_{}", response.status),
            if text.trim().is_empty() {
                format!("WNS returned HTTP {}", response.status)
            } else {
                text.chars().take(300).collect::<String>()
            },
            retryable,
            token_invalid,
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use sdkwork_open_push::{PushDeviceType, PushNotification, PushPlatform, PushTarget};

    #[tokio::test]
    async fn sends_wns_toast_to_channel_uri() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"access_token": "wns-token", "expires_in": 3600}))
            .expect("token");
        transport.push_response(200, Vec::new(), "text/plain");
        let client = WnsClient::new(
            WnsCredentials::new("ms-app://s-1-15-2", "secret"),
            transport.clone(),
        );
        let request = PushSendRequest {
            target: PushTarget {
                token: "https://db5.notify.windows.com/?token=abc".to_string(),
                platform: PushPlatform::Windows,
                device_type: PushDeviceType::Desktop,
            },
            notification: PushNotification {
                title: Some("Hello <all>".to_string()),
                body: Some("World".to_string()),
                ..PushNotification::default()
            },
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
        let sent = transport.last_request().expect("request");
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer wns-token")
        );
        let xml = String::from_utf8(sent.body.clone().expect("body")).expect("xml");
        assert!(xml.contains("Hello &lt;all&gt;"));
    }

    #[test]
    fn rejects_non_wns_channel_uri() {
        assert!(WnsClient::validate_channel_uri("https://evil.example.com/x").is_err());
        assert!(WnsClient::validate_channel_uri("http://db5.notify.windows.com/x").is_err());
    }
}

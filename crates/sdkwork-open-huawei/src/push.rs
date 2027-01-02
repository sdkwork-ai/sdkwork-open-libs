//! Huawei Push Kit server adapter.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushPriority, PushProvider, PushSendRequest};
use serde_json::{Value, json};
use tokio::sync::Mutex;

/// Stable provider code for Huawei Push Kit.
pub const HMS_PROVIDER_CODE: &str = "hms";
/// Huawei OAuth 2.0 token endpoint.
pub const HMS_TOKEN_URL: &str = "https://oauth-login.cloud.huawei.com/oauth2/v3/token";
/// Huawei Push Kit send endpoint root.
pub const HMS_SEND_ORIGIN: &str = "https://push-api.cloud.huawei.com";
const HMS_SUCCESS_CODE: &str = "80000000";

/// Huawei OAuth client credentials.
#[derive(Clone)]
pub struct HmsCredentials {
    /// OAuth client id (usually the app/client id).
    pub client_id: String,
    /// OAuth client secret.
    pub client_secret: String,
}

impl fmt::Debug for HmsCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HmsCredentials")
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl HmsCredentials {
    /// Creates OAuth client credentials.
    #[must_use]
    pub fn new(client_id: impl Into<String>, client_secret: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
        }
    }
}

#[derive(Clone)]
struct CachedToken {
    value: String,
    expires_at: Instant,
}

/// Huawei Push Kit provider client.
pub struct HmsClient {
    app_id: String,
    credentials: HmsCredentials,
    transport: Arc<dyn HttpTransport>,
    token_url: String,
    endpoint_origin: String,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for HmsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HmsClient")
            .field("app_id", &self.app_id)
            .field("token_url", &self.token_url)
            .field("endpoint_origin", &self.endpoint_origin)
            .finish_non_exhaustive()
    }
}

impl HmsClient {
    /// Creates a Huawei Push Kit client for one app id.
    #[must_use]
    pub fn new(
        app_id: impl Into<String>,
        credentials: HmsCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            credentials,
            transport,
            token_url: HMS_TOKEN_URL.to_string(),
            endpoint_origin: HMS_SEND_ORIGIN.to_string(),
            token_cache: Mutex::new(None),
        }
    }

    /// Overrides the OAuth token URL.
    #[must_use]
    pub fn with_token_url(mut self, token_url: impl Into<String>) -> Self {
        self.token_url = token_url.into();
        self
    }

    /// Overrides the Push Kit API origin.
    #[must_use]
    pub fn with_endpoint_origin(mut self, origin: impl Into<String>) -> Self {
        self.endpoint_origin = origin.into().trim_end_matches('/').to_string();
        self
    }

    async fn access_token(&self) -> Result<String> {
        let mut guard = self.token_cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.expires_at > Instant::now() + Duration::from_secs(60) {
                return Ok(cached.value.clone());
            }
        }
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "client_credentials")
            .append_pair("client_id", &self.credentials.client_id)
            .append_pair("client_secret", &self.credentials.client_secret)
            .finish();
        let request = HttpRequest::new(HttpMethod::Post, &self.token_url)
            .header("Accept", "application/json")
            .raw_body(form.into_bytes(), "application/x-www-form-urlencoded");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "Huawei token response is not JSON: {}",
                text.chars().take(160).collect::<String>()
            ))
        })?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                value
                    .get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("HMS_TOKEN_HTTP_ERROR"),
                value
                    .get("error_description")
                    .and_then(Value::as_str)
                    .unwrap_or("Huawei OAuth token request failed"),
                Some(response.status),
            ));
        }
        let token = value
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| {
                Error::InvalidResponse("Huawei token response is missing access_token".to_string())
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

    async fn invalidate_token(&self, token: &str) {
        let mut guard = self.token_cache.lock().await;
        if guard.as_ref().is_some_and(|cached| cached.value == token) {
            *guard = None;
        }
    }

    fn build_body(request: &PushSendRequest) -> Value {
        let notification = &request.notification;
        let mut message = serde_json::Map::new();
        message.insert("token".to_string(), json!([request.target.token]));
        let mut android = serde_json::Map::new();
        if let Some(ttl) = notification.ttl_seconds {
            android.insert("ttl".to_string(), Value::String(format!("{ttl}s")));
        }
        android.insert(
            "urgency".to_string(),
            Value::String(
                if matches!(
                    notification.priority,
                    PushPriority::High | PushPriority::Urgent
                ) {
                    "HIGH"
                } else {
                    "NORMAL"
                }
                .to_string(),
            ),
        );
        if let Some(collapse) = &notification.collapse_key {
            android.insert("bi_tag".to_string(), Value::String(collapse.clone()));
        }
        let mut android_notification = serde_json::Map::new();
        if let Some(title) = &notification.title {
            android_notification.insert("title".to_string(), Value::String(title.clone()));
        }
        if let Some(body) = &notification.body {
            android_notification.insert("body".to_string(), Value::String(body.clone()));
        }
        if let Some(image) = &notification.image_url {
            android_notification.insert("image".to_string(), Value::String(image.clone()));
        }
        if let Some(category) = &notification.category {
            android_notification.insert("channel_id".to_string(), Value::String(category.clone()));
        }
        if let Some(collapse) = &notification.collapse_key {
            android_notification.insert("tag".to_string(), Value::String(collapse.clone()));
        }
        if notification.is_visible() || !android_notification.is_empty() {
            android.insert(
                "notification".to_string(),
                Value::Object(android_notification),
            );
        }
        message.insert("android".to_string(), Value::Object(android));

        let mut top_notification = serde_json::Map::new();
        if let Some(title) = &notification.title {
            top_notification.insert("title".to_string(), Value::String(title.clone()));
        }
        if let Some(body) = &notification.body {
            top_notification.insert("body".to_string(), Value::String(body.clone()));
        }
        if let Some(image) = &notification.image_url {
            top_notification.insert("image".to_string(), Value::String(image.clone()));
        }
        if !top_notification.is_empty() {
            message.insert("notification".to_string(), Value::Object(top_notification));
        }
        if !notification.data.is_empty() {
            let serialized =
                serde_json::to_string(&notification.data).unwrap_or_else(|_| "{}".to_string());
            message.insert("data".to_string(), Value::String(serialized));
        }
        json!({"validate_only": false, "message": Value::Object(message)})
    }
}

fn response_code(value: &Value) -> String {
    value
        .get("code")
        .map(|code| match code {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        })
        .unwrap_or_else(|| "HMS_UNKNOWN".to_string())
}

#[async_trait]
impl PushProvider for HmsClient {
    fn provider_code(&self) -> &'static str {
        HMS_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "INVALID_TOKEN",
                "Huawei push token is required",
                false,
                true,
            ));
        }
        let body = Self::build_body(request);
        let url = format!("{}/v1/{}/messages:send", self.endpoint_origin, self.app_id);
        let mut refreshed = false;
        loop {
            let token = self.access_token().await?;
            let http_request = HttpRequest::new(HttpMethod::Post, &url)
                .header("authorization", format!("Bearer {token}"))
                .header("Accept", "application/json")
                .json_body(&body)?;
            let response = self.transport.send(http_request).await?;
            let text = response.text_lossy();
            let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let code = response_code(&value);
            if (200..300).contains(&response.status) && code == HMS_SUCCESS_CODE {
                return Ok(PushDeliveryResult::accepted(
                    value
                        .get("requestId")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                ));
            }
            let expired = matches!(code.as_str(), "80200001" | "80200003");
            if expired && !refreshed {
                self.invalidate_token(&token).await;
                refreshed = true;
                continue;
            }
            let raw_message = value
                .get("msg")
                .and_then(Value::as_str)
                .unwrap_or("Huawei Push Kit rejected the message");
            let message = raw_message.chars().take(300).collect::<String>();
            let token_invalid = code == "80300007"
                || (code == "80100000" && raw_message.contains(&request.target.token));
            let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504)
                || matches!(code.as_str(), "81000001" | "80000006");
            return Ok(PushDeliveryResult::rejected(
                code.chars().take(64).collect::<String>(),
                message,
                retryable,
                token_invalid,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use sdkwork_open_push::{PushDeviceType, PushNotification, PushPlatform, PushTarget};

    #[tokio::test]
    async fn caches_token_and_sends_hms_notification() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"access_token": "hw-token", "expires_in": 3600}))
            .expect("token");
        transport
            .push_json(&json!({"code": "80000000", "msg": "Success", "requestId": "req-1"}))
            .expect("send");
        let client = HmsClient::new(
            "app-1",
            HmsCredentials::new("client", "secret"),
            transport.clone(),
        );
        let request = PushSendRequest {
            target: PushTarget {
                token: "device-token".to_string(),
                platform: PushPlatform::HarmonyOs,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification {
                title: Some("Hello".to_string()),
                body: Some("World".to_string()),
                ttl_seconds: Some(120),
                ..PushNotification::default()
            },
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
        assert_eq!(result.provider_message_id.as_deref(), Some("req-1"));
        let sent = transport.last_request().expect("send request");
        assert_eq!(
            sent.url,
            "https://push-api.cloud.huawei.com/v1/app-1/messages:send"
        );
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "authorization" && value == "Bearer hw-token")
        );
        let body: Value =
            serde_json::from_slice(sent.body.as_deref().expect("body")).expect("json");
        assert_eq!(body["message"]["token"][0], "device-token");
        assert_eq!(body["message"]["android"]["ttl"], "120s");
    }

    #[tokio::test]
    async fn refreshes_expired_token_once() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"access_token": "old", "expires_in": 3600}))
            .expect("token");
        transport
            .push_json(&json!({"code": "80200003", "msg": "token expired"}))
            .expect("expired");
        transport
            .push_json(&json!({"access_token": "new", "expires_in": 3600}))
            .expect("token2");
        transport
            .push_json(&json!({"code": "80000000", "requestId": "req-2"}))
            .expect("ok");
        let client = HmsClient::new(
            "app-1",
            HmsCredentials::new("client", "secret"),
            transport.clone(),
        );
        let request = PushSendRequest {
            target: PushTarget {
                token: "device-token".to_string(),
                platform: PushPlatform::Android,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification::default(),
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
    }
}

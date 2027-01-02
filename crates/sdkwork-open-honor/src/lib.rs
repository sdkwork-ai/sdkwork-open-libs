//! Honor Push Kit server client.
//!
//! Honor Push Kit uses the same alert message envelope as Push Kit while
//! exposing its own send origin. This crate owns the Honor endpoints, OAuth
//! token exchange, and normalized delivery result mapping.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushPriority, PushProvider, PushSendRequest};
use serde_json::{Value, json};
use tokio::sync::Mutex;

/// Stable provider code for Honor Push Kit.
pub const HONOR_PROVIDER_CODE: &str = "honor";
/// Honor OAuth token endpoint.
pub const HONOR_TOKEN_URL: &str = "https://oauth-login.cloud.huawei.com/oauth2/v3/token";
/// Honor Push Kit send origin.
pub const HONOR_SEND_ORIGIN: &str = "https://push-drcn.hihonorcloud.com";
const HONOR_SUCCESS_CODE: &str = "80000000";

/// Honor OAuth client credentials.
#[derive(Clone)]
pub struct HonorCredentials {
    /// OAuth client id.
    pub client_id: String,
    /// OAuth client secret.
    pub client_secret: String,
}

impl fmt::Debug for HonorCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HonorCredentials")
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl HonorCredentials {
    /// Creates Honor credentials.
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

/// Honor Push Kit provider client.
pub struct HonorClient {
    app_id: String,
    credentials: HonorCredentials,
    transport: Arc<dyn HttpTransport>,
    token_url: String,
    endpoint_origin: String,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for HonorClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HonorClient")
            .field("app_id", &self.app_id)
            .field("token_url", &self.token_url)
            .field("endpoint_origin", &self.endpoint_origin)
            .finish_non_exhaustive()
    }
}

impl HonorClient {
    /// Creates an Honor Push Kit client.
    #[must_use]
    pub fn new(
        app_id: impl Into<String>,
        credentials: HonorCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            credentials,
            transport,
            token_url: HONOR_TOKEN_URL.to_string(),
            endpoint_origin: HONOR_SEND_ORIGIN.to_string(),
            token_cache: Mutex::new(None),
        }
    }

    /// Overrides the OAuth token URL.
    #[must_use]
    pub fn with_token_url(mut self, token_url: impl Into<String>) -> Self {
        self.token_url = token_url.into();
        self
    }

    /// Overrides the send origin.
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
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Post, &self.token_url)
                    .header("Accept", "application/json")
                    .raw_body(form.into_bytes(), "application/x-www-form-urlencoded"),
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "Honor token response is not JSON: {}",
                text.chars().take(160).collect::<String>()
            ))
        })?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                value
                    .get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("HONOR_TOKEN_HTTP_ERROR"),
                "Honor OAuth token request failed",
                Some(response.status),
            ));
        }
        let token = value
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                Error::InvalidResponse("Honor token response is missing access_token".to_string())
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
        if !android_notification.is_empty() {
            android.insert(
                "notification".to_string(),
                Value::Object(android_notification),
            );
        }
        message.insert("android".to_string(), Value::Object(android));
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
        .unwrap_or_else(|| "HONOR_UNKNOWN".to_string())
}

#[async_trait]
impl PushProvider for HonorClient {
    fn provider_code(&self) -> &'static str {
        HONOR_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "INVALID_TOKEN",
                "Honor push token is required",
                false,
                true,
            ));
        }
        let body = Self::build_body(request);
        let url = format!("{}/v1/{}/messages:send", self.endpoint_origin, self.app_id);
        let mut refreshed = false;
        loop {
            let token = self.access_token().await?;
            let response = self
                .transport
                .send(
                    HttpRequest::new(HttpMethod::Post, &url)
                        .header("authorization", format!("Bearer {token}"))
                        .header("Accept", "application/json")
                        .json_body(&body)?,
                )
                .await?;
            let text = response.text_lossy();
            let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let code = response_code(&value);
            if (200..300).contains(&response.status) && code == HONOR_SUCCESS_CODE {
                return Ok(PushDeliveryResult::accepted(
                    value
                        .get("requestId")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                ));
            }
            if matches!(code.as_str(), "80200001" | "80200003") && !refreshed {
                self.invalidate_token(&token).await;
                refreshed = true;
                continue;
            }
            let raw_message = value
                .get("msg")
                .and_then(Value::as_str)
                .unwrap_or("Honor Push Kit rejected the message");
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
    async fn sends_honor_message_to_honor_origin() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"access_token": "honor-token", "expires_in": 3600}))
            .expect("token");
        transport
            .push_json(&json!({"code": "80000000", "requestId": "req-1"}))
            .expect("send");
        let client = HonorClient::new(
            "honor-app",
            HonorCredentials::new("client", "secret"),
            transport.clone(),
        );
        let request = PushSendRequest {
            target: PushTarget {
                token: "token-1".to_string(),
                platform: PushPlatform::Android,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification {
                title: Some("Hello".to_string()),
                body: Some("World".to_string()),
                ..PushNotification::default()
            },
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
        let sent = transport.last_request().expect("request");
        assert_eq!(
            sent.url,
            "https://push-drcn.hihonorcloud.com/v1/honor-app/messages:send"
        );
    }
}

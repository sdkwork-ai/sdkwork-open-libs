//! OPPO Push server client.
//!
//! Covers `/server/v1/auth` (SHA-256 signature over
//! `app_key + timestamp + master_secret`) and the notification unicast endpoint.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushProvider, PushSendRequest};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;
use url::form_urlencoded;

/// Stable provider code for OPPO Push.
pub const OPPO_PROVIDER_CODE: &str = "oppo";
/// OPPO Push production origin.
pub const OPPO_PUSH_ORIGIN: &str = "https://api.push.oppomobile.com";

/// OPPO Push application credentials.
#[derive(Clone)]
pub struct OppoCredentials {
    /// OPPO application key.
    pub app_key: String,
    /// OPPO master secret.
    pub master_secret: String,
}

impl fmt::Debug for OppoCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OppoCredentials")
            .field("app_key", &self.app_key)
            .finish_non_exhaustive()
    }
}

impl OppoCredentials {
    /// Creates OPPO Push credentials.
    #[must_use]
    pub fn new(app_key: impl Into<String>, master_secret: impl Into<String>) -> Self {
        Self {
            app_key: app_key.into(),
            master_secret: master_secret.into(),
        }
    }
}

#[derive(Clone)]
struct CachedToken {
    value: String,
    expires_at: Instant,
}

/// OPPO Push provider client.
pub struct OppoClient {
    credentials: OppoCredentials,
    channel_id: Option<String>,
    origin: String,
    transport: Arc<dyn HttpTransport>,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for OppoClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OppoClient")
            .field("origin", &self.origin)
            .field("channel_id", &self.channel_id)
            .finish_non_exhaustive()
    }
}

impl OppoClient {
    /// Creates an OPPO Push client.
    #[must_use]
    pub fn new(credentials: OppoCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            channel_id: None,
            origin: OPPO_PUSH_ORIGIN.to_string(),
            transport,
            token_cache: Mutex::new(None),
        }
    }

    /// Sets the default notification channel id.
    #[must_use]
    pub fn with_channel_id(mut self, channel_id: impl Into<String>) -> Self {
        self.channel_id = Some(channel_id.into());
        self
    }

    /// Overrides the OPPO Push origin.
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = origin.into().trim_end_matches('/').to_string();
        self
    }

    fn sign(&self, timestamp: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.credentials.app_key.as_bytes());
        hasher.update(timestamp.as_bytes());
        hasher.update(self.credentials.master_secret.as_bytes());
        hex::encode(hasher.finalize())
    }

    async fn auth_token(&self, force_refresh: bool) -> Result<String> {
        let mut guard = self.token_cache.lock().await;
        if !force_refresh {
            if let Some(cached) = guard.as_ref() {
                if cached.expires_at > Instant::now() + Duration::from_secs(120) {
                    return Ok(cached.value.clone());
                }
            }
        }
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Crypto(error.to_string()))?
            .as_millis()
            .to_string();
        let sign = self.sign(&timestamp);
        let body = form_urlencoded::Serializer::new(String::new())
            .append_pair("app_key", &self.credentials.app_key)
            .append_pair("sign", &sign)
            .append_pair("timestamp", &timestamp)
            .finish();
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Post, format!("{}/server/v1/auth", self.origin))
                    .header("Accept", "application/json")
                    .raw_body(body.into_bytes(), "application/x-www-form-urlencoded"),
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "OPPO auth response is not JSON: {}",
                text.chars().take(160).collect::<String>()
            ))
        })?;
        let code = value.get("code").and_then(Value::as_i64).unwrap_or(-1);
        let token = value
            .get("data")
            .and_then(|data| data.get("auth_token"))
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty());
        if !(200..300).contains(&response.status) || code != 0 {
            let message = value
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("OPPO auth failed");
            return Err(Error::provider(
                format!("OPPO_AUTH_{code}"),
                message,
                Some(response.status),
            ));
        }
        let token = token.ok_or_else(|| {
            Error::InvalidResponse("OPPO auth response is missing auth_token".to_string())
        })?;
        *guard = Some(CachedToken {
            value: token.to_string(),
            expires_at: Instant::now() + Duration::from_secs(23 * 3600),
        });
        Ok(token.to_string())
    }

    fn build_message(&self, request: &PushSendRequest) -> Value {
        let notification = &request.notification;
        let mut message = serde_json::Map::new();
        message.insert("target_type".to_string(), Value::from(2));
        message.insert(
            "target_value".to_string(),
            Value::String(request.target.token.clone()),
        );
        let mut payload = serde_json::Map::new();
        if let Some(title) = &notification.title {
            payload.insert("title".to_string(), Value::String(title.clone()));
        }
        if let Some(body) = &notification.body {
            payload.insert("content".to_string(), Value::String(body.clone()));
        }
        if let Some(click_action) = &notification.click_action {
            payload.insert("click_action_type".to_string(), Value::from(2));
            payload.insert(
                "click_action_url".to_string(),
                Value::String(click_action.clone()),
            );
        }
        if let Some(channel_id) = notification.category.as_ref().or(self.channel_id.as_ref()) {
            payload.insert("channel_id".to_string(), Value::String(channel_id.clone()));
        }
        if let Some(collapse) = &notification.collapse_key {
            payload.insert(
                "app_message_id".to_string(),
                Value::String(collapse.clone()),
            );
        }
        if let Some(ttl) = notification.ttl_seconds {
            payload.insert("off_line_ttl".to_string(), Value::from(ttl));
        }
        if !notification.data.is_empty() {
            payload.insert(
                "action_parameters".to_string(),
                Value::String(
                    serde_json::to_string(&notification.data).unwrap_or_else(|_| "{}".to_string()),
                ),
            );
        }
        message.insert("notification".to_string(), Value::Object(payload));
        Value::Object(message)
    }
}

#[async_trait]
impl PushProvider for OppoClient {
    fn provider_code(&self) -> &'static str {
        OPPO_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "INVALID_REGISTRATION",
                "OPPO registration id is required",
                false,
                true,
            ));
        }
        let message = self.build_message(request);
        let mut refreshed = false;
        loop {
            let auth_token = self.auth_token(refreshed).await?;
            let body = form_urlencoded::Serializer::new(String::new())
                .append_pair("auth_token", &auth_token)
                .append_pair("message", &message.to_string())
                .finish();
            let response = self
                .transport
                .send(
                    HttpRequest::new(
                        HttpMethod::Post,
                        format!("{}/server/v1/message/notification/unicast", self.origin),
                    )
                    .header("Accept", "application/json")
                    .raw_body(body.into_bytes(), "application/x-www-form-urlencoded"),
                )
                .await?;
            let text = response.text_lossy();
            let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let code = value.get("code").and_then(Value::as_i64).unwrap_or(-1);
            if (200..300).contains(&response.status) && code == 0 {
                let provider_message_id = value
                    .get("data")
                    .and_then(|data| data.get("messageId"))
                    .or_else(|| value.get("data").and_then(|data| data.get("message_id")))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                return Ok(PushDeliveryResult::accepted(provider_message_id));
            }
            // Public return codes for a missing/invalid auth token.
            if matches!(code, 14 | 15 | 29) && !refreshed {
                refreshed = true;
                continue;
            }
            let message_text = value
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("OPPO Push rejected the message")
                .chars()
                .take(300)
                .collect::<String>();
            let lower = message_text.to_ascii_lowercase();
            let token_invalid = code == 1000 || lower.contains("registration_id");
            let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504);
            return Ok(PushDeliveryResult::rejected(
                format!("OPPO_{code}"),
                message_text,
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
    use serde_json::json;

    #[tokio::test]
    async fn authenticates_and_sends_oppo_unicast() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"code": 0, "data": {"auth_token": "oppo-token"}}))
            .expect("auth");
        transport
            .push_json(&json!({"code": 0, "data": {"messageId": "oppo-msg"}}))
            .expect("send");
        let client = OppoClient::new(
            OppoCredentials::new("app-key", "master-secret"),
            transport.clone(),
        );
        let request = PushSendRequest {
            target: PushTarget {
                token: "reg-1".to_string(),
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
        assert_eq!(result.provider_message_id.as_deref(), Some("oppo-msg"));
        let sent = transport.last_request().expect("send request");
        assert_eq!(
            sent.url,
            "https://api.push.oppomobile.com/server/v1/message/notification/unicast"
        );
        let body = String::from_utf8(sent.body.clone().expect("body")).expect("utf8");
        assert!(body.contains("auth_token=oppo-token"));
        assert!(body.contains("target_type"));
    }
}

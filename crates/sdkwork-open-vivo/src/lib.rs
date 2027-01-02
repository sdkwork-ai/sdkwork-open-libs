//! vivo Push server client.
//!
//! Implements `/message/auth` (MD5 over `appId + appKey + timestamp + appSecret`)
//! and `/message/send` single-device notification delivery.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use md5::{Digest, Md5};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushProvider, PushSendRequest};
use serde_json::{Value, json};
use tokio::sync::Mutex;

/// Stable provider code for vivo Push.
pub const VIVO_PROVIDER_CODE: &str = "vivo";
/// vivo Push production origin.
pub const VIVO_PUSH_ORIGIN: &str = "https://api-push.vivo.com.cn";

/// vivo Push application credentials.
#[derive(Clone)]
pub struct VivoCredentials {
    /// Numeric vivo application id.
    pub app_id: i64,
    /// vivo application key.
    pub app_key: String,
    /// vivo application secret.
    pub app_secret: String,
}

impl fmt::Debug for VivoCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VivoCredentials")
            .field("app_id", &self.app_id)
            .field("app_key", &self.app_key)
            .finish_non_exhaustive()
    }
}

impl VivoCredentials {
    /// Creates vivo Push credentials.
    #[must_use]
    pub fn new(app_id: i64, app_key: impl Into<String>, app_secret: impl Into<String>) -> Self {
        Self {
            app_id,
            app_key: app_key.into(),
            app_secret: app_secret.into(),
        }
    }
}

#[derive(Clone)]
struct CachedToken {
    value: String,
    expires_at: Instant,
}

/// vivo Push provider client.
pub struct VivoClient {
    credentials: VivoCredentials,
    origin: String,
    transport: Arc<dyn HttpTransport>,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for VivoClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VivoClient")
            .field("app_id", &self.credentials.app_id)
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

impl VivoClient {
    /// Creates a vivo Push client.
    #[must_use]
    pub fn new(credentials: VivoCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            origin: VIVO_PUSH_ORIGIN.to_string(),
            transport,
            token_cache: Mutex::new(None),
        }
    }

    /// Overrides the vivo Push origin.
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = origin.into().trim_end_matches('/').to_string();
        self
    }

    fn sign(&self, timestamp: &str) -> String {
        let mut hasher = Md5::new();
        hasher.update(self.credentials.app_id.to_string().as_bytes());
        hasher.update(self.credentials.app_key.as_bytes());
        hasher.update(timestamp.as_bytes());
        hasher.update(self.credentials.app_secret.as_bytes());
        hex::encode(hasher.finalize())
    }

    async fn auth_token(&self, force_refresh: bool) -> Result<String> {
        let mut guard = self.token_cache.lock().await;
        if !force_refresh {
            if let Some(cached) = guard.as_ref() {
                if cached.expires_at > Instant::now() + Duration::from_secs(300) {
                    return Ok(cached.value.clone());
                }
            }
        }
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Crypto(error.to_string()))?
            .as_millis()
            .to_string();
        let body = json!({
            "appId": self.credentials.app_id,
            "appKey": self.credentials.app_key,
            "timestamp": timestamp.parse::<i64>().unwrap_or_default(),
            "sign": self.sign(&timestamp),
        });
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Post, format!("{}/message/auth", self.origin))
                    .header("Accept", "application/json")
                    .json_body(&body)?,
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "vivo auth response is not JSON: {}",
                text.chars().take(160).collect::<String>()
            ))
        })?;
        let result = value.get("result").and_then(Value::as_i64).unwrap_or(-1);
        if !(200..300).contains(&response.status) || result != 0 {
            return Err(Error::provider(
                format!("VIVO_AUTH_{result}"),
                value
                    .get("desc")
                    .and_then(Value::as_str)
                    .unwrap_or("vivo auth failed"),
                Some(response.status),
            ));
        }
        let token = value
            .get("authToken")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| {
                Error::InvalidResponse("vivo auth response is missing authToken".to_string())
            })?;
        *guard = Some(CachedToken {
            value: token.to_string(),
            expires_at: Instant::now() + Duration::from_secs(23 * 3600),
        });
        Ok(token.to_string())
    }

    fn build_body(&self, request: &PushSendRequest) -> Value {
        let notification = &request.notification;
        let mut body = serde_json::Map::new();
        body.insert("appId".to_string(), Value::from(self.credentials.app_id));
        body.insert(
            "regId".to_string(),
            Value::String(request.target.token.clone()),
        );
        body.insert("notifyType".to_string(), Value::from(4));
        if let Some(title) = &notification.title {
            body.insert("title".to_string(), Value::String(title.clone()));
        }
        if let Some(content) = &notification.body {
            body.insert("content".to_string(), Value::String(content.clone()));
        }
        if let Some(ttl) = notification.ttl_seconds {
            body.insert("timeToLive".to_string(), Value::from(ttl.max(60)));
        }
        if let Some(click_action) = &notification.click_action {
            body.insert("skipType".to_string(), Value::from(2));
            body.insert(
                "skipContent".to_string(),
                Value::String(click_action.clone()),
            );
        }
        if let Some(collapse) = &notification.collapse_key {
            body.insert("notifyId".to_string(), Value::String(collapse.clone()));
        }
        if !notification.data.is_empty() {
            body.insert(
                "clientCustomMap".to_string(),
                serde_json::to_value(&notification.data).unwrap_or(Value::Null),
            );
        }
        Value::Object(body)
    }
}

#[async_trait]
impl PushProvider for VivoClient {
    fn provider_code(&self) -> &'static str {
        VIVO_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "INVALID_REG_ID",
                "vivo regId is required",
                false,
                true,
            ));
        }
        let body = self.build_body(request);
        let mut refreshed = false;
        loop {
            let token = self.auth_token(refreshed).await?;
            let response = self
                .transport
                .send(
                    HttpRequest::new(HttpMethod::Post, format!("{}/message/send", self.origin))
                        .header("Accept", "application/json")
                        .header("authToken", &token)
                        .json_body(&body)?,
                )
                .await?;
            let text = response.text_lossy();
            let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let result = value.get("result").and_then(Value::as_i64).unwrap_or(-1);
            if (200..300).contains(&response.status) && result == 0 {
                let provider_message_id = value
                    .get("taskId")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| value.get("taskId").map(Value::to_string));
                return Ok(PushDeliveryResult::accepted(provider_message_id));
            }
            if (matches!(response.status, 401) || matches!(result, 10250 | 10301)) && !refreshed {
                refreshed = true;
                continue;
            }
            let message_text = value
                .get("desc")
                .and_then(Value::as_str)
                .unwrap_or("vivo Push rejected the message")
                .chars()
                .take(300)
                .collect::<String>();
            let lower = message_text.to_ascii_lowercase();
            let token_invalid = lower.contains("invaliduser")
                || lower.contains("regid")
                || matches!(result, 10302 | 10303);
            let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504)
                || matches!(result, 10070 | 10093);
            return Ok(PushDeliveryResult::rejected(
                format!("VIVO_{result}"),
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

    #[tokio::test]
    async fn authenticates_and_sends_vivo_single_message() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"result": 0, "desc": "ok", "authToken": "vivo-token"}))
            .expect("auth");
        transport
            .push_json(&json!({"result": 0, "desc": "ok", "taskId": "vivo-task"}))
            .expect("send");
        let client = VivoClient::new(
            VivoCredentials::new(10004, "app-key", "app-secret"),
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
        assert_eq!(result.provider_message_id.as_deref(), Some("vivo-task"));
        let sent = transport.last_request().expect("send request");
        assert_eq!(sent.url, "https://api-push.vivo.com.cn/message/send");
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "authToken" && value == "vivo-token")
        );
    }
}

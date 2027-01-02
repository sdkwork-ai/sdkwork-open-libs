//! Meizu Flyme Push server client.
//!
//! Implements the signed form API (`pushByPushId`) with
//! `sign = MD5(sorted(key=value) + appSecret)`.

#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use md5::{Digest, Md5};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushProvider, PushSendRequest};
use serde_json::{Value, json};
use url::form_urlencoded;

/// Stable provider code for Meizu Push.
pub const MEIZU_PROVIDER_CODE: &str = "meizu";
/// Meizu Push production origin.
pub const MEIZU_PUSH_ORIGIN: &str = "https://api-push.meizu.com";
const MEIZU_SUCCESS_CODE: i64 = 200;

/// Meizu Push application credentials.
#[derive(Clone)]
pub struct MeizuCredentials {
    /// Meizu application id.
    pub app_id: String,
    /// Meizu application secret.
    pub app_secret: String,
}

impl fmt::Debug for MeizuCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MeizuCredentials")
            .field("app_id", &self.app_id)
            .finish_non_exhaustive()
    }
}

impl MeizuCredentials {
    /// Creates Meizu Push credentials.
    #[must_use]
    pub fn new(app_id: impl Into<String>, app_secret: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            app_secret: app_secret.into(),
        }
    }
}

/// Meizu Flyme Push provider client.
pub struct MeizuClient {
    credentials: MeizuCredentials,
    origin: String,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for MeizuClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MeizuClient")
            .field("app_id", &self.credentials.app_id)
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

impl MeizuClient {
    /// Creates a Meizu Push client.
    #[must_use]
    pub fn new(credentials: MeizuCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            origin: MEIZU_PUSH_ORIGIN.to_string(),
            transport,
        }
    }

    /// Overrides the Meizu Push origin.
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = origin.into().trim_end_matches('/').to_string();
        self
    }

    fn sign(params: &BTreeMap<String, String>, secret: &str) -> String {
        let mut hasher = Md5::new();
        for (key, value) in params {
            hasher.update(key.as_bytes());
            hasher.update(b"=");
            hasher.update(value.as_bytes());
        }
        hasher.update(secret.as_bytes());
        hex::encode(hasher.finalize())
    }

    fn build_message(&self, request: &PushSendRequest) -> Value {
        let notification = &request.notification;
        let mut message = serde_json::Map::new();
        let mut notice = serde_json::Map::new();
        if let Some(title) = &notification.title {
            notice.insert("title".to_string(), Value::String(title.clone()));
        }
        if let Some(content) = &notification.body {
            notice.insert("content".to_string(), Value::String(content.clone()));
        }
        notice.insert("noticeMsgType".to_string(), Value::from(0));
        message.insert("noticeBarInfo".to_string(), Value::Object(notice));
        let mut push_time = serde_json::Map::new();
        push_time.insert("offLine".to_string(), Value::from(1));
        if let Some(ttl) = notification.ttl_seconds {
            push_time.insert(
                "validTime".to_string(),
                Value::from(u64::from(ttl).saturating_mul(1000)),
            );
        }
        message.insert("pushTimeInfo".to_string(), Value::Object(push_time));
        if let Some(click_action) = &notification.click_action {
            message.insert(
                "clickTypeInfo".to_string(),
                json!({"clickType": 2, "url": click_action}),
            );
        }
        if !notification.data.is_empty() {
            let mut extra = serde_json::Map::new();
            for (key, value) in &notification.data {
                extra.insert(key.clone(), Value::String(value.clone()));
            }
            message.insert("extra".to_string(), Value::Object(extra));
        }
        Value::Object(message)
    }
}

#[async_trait]
impl PushProvider for MeizuClient {
    fn provider_code(&self) -> &'static str {
        MEIZU_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "INVALID_PUSH_ID",
                "Meizu push id is required",
                false,
                true,
            ));
        }
        let mut params = BTreeMap::new();
        params.insert("appId".to_string(), self.credentials.app_id.clone());
        params.insert("pushIds".to_string(), request.target.token.clone());
        params.insert(
            "messageJson".to_string(),
            self.build_message(request).to_string(),
        );
        let sign = Self::sign(&params, &self.credentials.app_secret);
        let body = {
            let mut form = form_urlencoded::Serializer::new(String::new());
            for (key, value) in &params {
                form.append_pair(key, value);
            }
            form.append_pair("sign", &sign);
            form.finish()
        };
        let response = self
            .transport
            .send(
                HttpRequest::new(
                    HttpMethod::Post,
                    format!(
                        "{}/garcia/api/server/push/varnished/pushByPushId",
                        self.origin
                    ),
                )
                .header("Accept", "application/json")
                .raw_body(body.into_bytes(), "application/x-www-form-urlencoded"),
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "Meizu response is not JSON: {}",
                text.chars().take(160).collect::<String>()
            ))
        })?;
        let code = value.get("code").and_then(Value::as_i64).unwrap_or(-1);
        if (200..300).contains(&response.status) && code == MEIZU_SUCCESS_CODE {
            let provider_message_id = value
                .get("value")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| value.get("messageId").map(Value::to_string));
            return Ok(PushDeliveryResult::accepted(provider_message_id));
        }
        let message_text = value
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Meizu Push rejected the message")
            .chars()
            .take(300)
            .collect::<String>();
        let lower = message_text.to_ascii_lowercase();
        let token_invalid = lower.contains("pushid")
            || lower.contains("push id")
            || matches!(code, 110004 | 110005 | 2000);
        let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504)
            || matches!(code, 1001 | 1003 | 110010);
        Ok(PushDeliveryResult::rejected(
            format!("MEIZU_{code}"),
            message_text,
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
    async fn signs_and_sends_meizu_notification() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"code": 200, "message": "success", "value": "mz-1"}))
            .expect("response");
        let client = MeizuClient::new(MeizuCredentials::new("10000", "secret"), transport.clone());
        let request = PushSendRequest {
            target: PushTarget {
                token: "push-id".to_string(),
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
        assert_eq!(result.provider_message_id.as_deref(), Some("mz-1"));
        let sent = transport.last_request().expect("request");
        assert_eq!(
            sent.url,
            "https://api-push.meizu.com/garcia/api/server/push/varnished/pushByPushId"
        );
        let body = String::from_utf8(sent.body.clone().expect("body")).expect("utf8");
        assert!(body.contains("sign="));
        assert!(body.contains("pushIds=push-id"));
    }
}

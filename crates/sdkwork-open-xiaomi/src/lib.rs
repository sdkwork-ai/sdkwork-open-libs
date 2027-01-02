//! Xiaomi MiPush server client.
//!
//! Implements the v3 registration-id send API with `Authorization: key=<secret>`
//! and form-encoded parameters. Pass-through (silent) messages use
//! `pass_through=1`; visible notifications use the Android notification fields.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushProvider, PushSendRequest};
use serde_json::Value;
use url::form_urlencoded;

/// Stable provider code for Xiaomi MiPush.
pub const XIAOMI_PROVIDER_CODE: &str = "xiaomi";
/// Xiaomi MiPush production origin.
pub const XIAOMI_SEND_ORIGIN: &str = "https://api.xmpush.xiaomi.com";

/// Xiaomi MiPush client configuration.
pub struct XiaomiClient {
    app_secret: String,
    package_name: Option<String>,
    origin: String,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for XiaomiClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("XiaomiClient")
            .field("package_name", &self.package_name)
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

impl XiaomiClient {
    /// Creates a MiPush client.
    #[must_use]
    pub fn new(app_secret: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            app_secret: app_secret.into(),
            package_name: None,
            origin: XIAOMI_SEND_ORIGIN.to_string(),
            transport,
        }
    }

    /// Restricts delivery to one Android package name.
    #[must_use]
    pub fn with_package_name(mut self, package_name: impl Into<String>) -> Self {
        self.package_name = Some(package_name.into());
        self
    }

    /// Overrides the MiPush origin (regional or test endpoint).
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = origin.into().trim_end_matches('/').to_string();
        self
    }

    fn build_form(&self, request: &PushSendRequest) -> String {
        let notification = &request.notification;
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("registration_id", &request.target.token);
        let payload =
            serde_json::to_string(&notification.data).unwrap_or_else(|_| "{}".to_string());
        form.append_pair("payload", &payload);
        if notification.silent && !notification.is_visible() {
            form.append_pair("pass_through", "1");
        } else {
            form.append_pair("pass_through", "0");
            form.append_pair("notify_type", "-1");
            if let Some(title) = &notification.title {
                form.append_pair("title", title);
            }
            if let Some(body) = &notification.body {
                form.append_pair("description", body);
            }
            if let Some(click_action) = &notification.click_action {
                form.append_pair("extra.notify_effect", "2");
                form.append_pair("extra.web_uri", click_action);
            }
            if let Some(category) = &notification.category {
                form.append_pair("extra.channel_id", category);
            }
            if let Some(collapse) = &notification.collapse_key {
                form.append_pair("notify_id", collapse);
            }
        }
        if let Some(package_name) = &self.package_name {
            form.append_pair("restricted_package_name", package_name);
        }
        if let Some(ttl) = notification.ttl_seconds {
            form.append_pair("time_to_live", &(u64::from(ttl) * 1000).to_string());
        }
        for (key, value) in &notification.data {
            form.append_pair(&format!("extra.{key}"), value);
        }
        form.finish()
    }
}

#[async_trait]
impl PushProvider for XiaomiClient {
    fn provider_code(&self) -> &'static str {
        XIAOMI_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "INVALID_REGISTRATION",
                "Xiaomi registration id is required",
                false,
                true,
            ));
        }
        let url = format!("{}/v3/message/regid", self.origin);
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Post, url)
                    .header("Authorization", format!("key={}", self.app_secret))
                    .header("Accept", "application/json")
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .raw_body(
                        self.build_form(request).into_bytes(),
                        "application/x-www-form-urlencoded",
                    ),
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            Error::InvalidResponse(format!(
                "Xiaomi response is not JSON: {}",
                text.chars().take(160).collect::<String>()
            ))
        })?;
        let code = value
            .get("code")
            .map(|code| match code {
                Value::Number(number) => number.to_string(),
                Value::String(text) => text.clone(),
                _ => "XIAOMI_UNKNOWN".to_string(),
            })
            .unwrap_or_else(|| "XIAOMI_UNKNOWN".to_string());
        let ok = (200..300).contains(&response.status)
            && (code == "0" || value.get("result").and_then(Value::as_str) == Some("ok"));
        if ok {
            let provider_message_id = value
                .get("data")
                .and_then(|data| data.get("id"))
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    value
                        .get("trace_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                });
            return Ok(PushDeliveryResult::accepted(provider_message_id));
        }
        let message = value
            .get("reason")
            .or_else(|| value.get("info"))
            .or_else(|| value.get("description"))
            .and_then(Value::as_str)
            .unwrap_or("Xiaomi MiPush rejected the message")
            .chars()
            .take(300)
            .collect::<String>();
        let lower = message.to_ascii_lowercase();
        let token_invalid = lower.contains("invalid registration")
            || lower.contains("not registered")
            || lower.contains("invalid regid")
            || code == "20301";
        let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504)
            || matches!(code.as_str(), "1003" | "500");
        Ok(PushDeliveryResult::rejected(
            code.chars().take(64).collect::<String>(),
            message,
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
    use serde_json::json;

    #[tokio::test]
    async fn sends_xiaomi_notification_with_key_authorization() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"result": "ok", "code": 0, "data": {"id": "mi-1"}}))
            .expect("response");
        let client =
            XiaomiClient::new("secret", transport.clone()).with_package_name("com.example");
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
        assert_eq!(result.provider_message_id.as_deref(), Some("mi-1"));
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.url, "https://api.xmpush.xiaomi.com/v3/message/regid");
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "key=secret")
        );
        let body = String::from_utf8(sent.body.clone().expect("body")).expect("utf8");
        assert!(body.contains("registration_id=reg-1"));
        assert!(body.contains("restricted_package_name=com.example"));
    }
}

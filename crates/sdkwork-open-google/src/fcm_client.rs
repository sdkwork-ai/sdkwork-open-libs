//! Firebase Cloud Messaging HTTP v1 provider adapter.

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open_core::{
    AccessTokenProvider, Error, HttpMethod, HttpRequest, HttpTransport, Result,
};
use sdkwork_open_push::{PushDeliveryResult, PushPriority, PushProvider, PushSendRequest};
use serde_json::{Value, json};

use crate::fcm::{FcmServiceAccount, v1_send_url};
use crate::scopes::GOOGLE_FIREBASE_MESSAGING_SCOPE;
use crate::service_account::{GoogleServiceAccount, GoogleServiceAccountTokenProvider};

/// Stable provider code for FCM.
pub const FCM_PROVIDER_CODE: &str = "fcm";

/// FCM HTTP v1 client for one Firebase project.
pub struct FcmClient {
    project_id: String,
    token_provider: Arc<dyn AccessTokenProvider>,
    transport: Arc<dyn HttpTransport>,
    send_url: Option<String>,
}

impl fmt::Debug for FcmClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FcmClient")
            .field("project_id", &self.project_id)
            .field("send_url", &self.send_url)
            .finish_non_exhaustive()
    }
}

impl FcmClient {
    /// Creates an FCM client from a project id and an injected access-token provider.
    #[must_use]
    pub fn new_with_token_provider(
        project_id: impl Into<String>,
        token_provider: Arc<dyn AccessTokenProvider>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            project_id: project_id.into(),
            token_provider,
            transport,
            send_url: None,
        }
    }

    /// Creates an FCM client from a Firebase service-account JSON document.
    ///
    /// # Errors
    ///
    /// Returns configuration or crypto errors when the service account cannot
    /// be parsed or its key cannot be loaded.
    pub fn from_service_account(
        project_id: impl Into<String>,
        service_account_json: &str,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<Self> {
        let parsed = FcmServiceAccount::from_json(service_account_json)?;
        let account = GoogleServiceAccount::new(
            parsed.client_email.clone(),
            parsed.private_key.clone(),
            &[GOOGLE_FIREBASE_MESSAGING_SCOPE],
        )?
        .with_token_uri(parsed.token_uri.clone());
        let token_provider = Arc::new(GoogleServiceAccountTokenProvider::new(
            account,
            transport.clone(),
        ));
        Ok(Self::new_with_token_provider(
            project_id,
            token_provider,
            transport,
        ))
    }

    /// Overrides the FCM send URL (emulator or relay endpoint).
    #[must_use]
    pub fn with_send_url(mut self, send_url: impl Into<String>) -> Self {
        self.send_url = Some(send_url.into());
        self
    }

    fn send_url(&self) -> String {
        self.send_url
            .clone()
            .unwrap_or_else(|| v1_send_url(&self.project_id))
    }

    fn build_body(request: &PushSendRequest) -> Value {
        let notification = &request.notification;
        let mut message = serde_json::Map::new();
        message.insert(
            "token".to_string(),
            Value::String(request.target.token.clone()),
        );
        if notification.is_visible() {
            let mut rendered = serde_json::Map::new();
            if let Some(title) = &notification.title {
                rendered.insert("title".to_string(), Value::String(title.clone()));
            }
            if let Some(body) = &notification.body {
                rendered.insert("body".to_string(), Value::String(body.clone()));
            }
            if let Some(image) = &notification.image_url {
                rendered.insert("image".to_string(), Value::String(image.clone()));
            }
            message.insert("notification".to_string(), Value::Object(rendered));
        }
        if !notification.data.is_empty() {
            let data: serde_json::Map<String, Value> = notification
                .data
                .iter()
                .map(|(key, value)| (key.clone(), Value::String(value.clone())))
                .collect();
            message.insert("data".to_string(), Value::Object(data));
        }

        let mut android = serde_json::Map::new();
        android.insert(
            "priority".to_string(),
            Value::String(
                match notification.priority {
                    PushPriority::High | PushPriority::Urgent => "HIGH",
                    PushPriority::Low | PushPriority::Normal => "NORMAL",
                }
                .to_string(),
            ),
        );
        if let Some(ttl) = notification.ttl_seconds {
            android.insert("ttl".to_string(), Value::String(format!("{ttl}s")));
        }
        if let Some(collapse) = &notification.collapse_key {
            android.insert("collapseKey".to_string(), Value::String(collapse.clone()));
        }
        if let Some(category) = &notification.category {
            android.insert(
                "notification".to_string(),
                json!({"channel_id": category, "tag": category}),
            );
        }
        message.insert("android".to_string(), Value::Object(android));

        let mut apns = serde_json::Map::new();
        apns.insert(
            "headers".to_string(),
            json!({
                "apns-priority": if matches!(notification.priority, PushPriority::High | PushPriority::Urgent) { "10" } else { "5" },
                "apns-push-type": if notification.silent && !notification.is_visible() { "background" } else { "alert" },
            }),
        );
        let mut aps = serde_json::Map::new();
        if notification.silent {
            aps.insert("content-available".to_string(), Value::from(1));
        }
        if let Some(sound) = &notification.sound {
            aps.insert("sound".to_string(), Value::String(sound.clone()));
        }
        if let Some(badge) = notification.badge {
            aps.insert("badge".to_string(), Value::from(badge));
        }
        if let Some(category) = &notification.category {
            aps.insert("category".to_string(), Value::String(category.clone()));
        }
        if let Some(thread_id) = &notification.thread_id {
            aps.insert("thread-id".to_string(), Value::String(thread_id.clone()));
        }
        apns.insert("payload".to_string(), json!({"aps": Value::Object(aps)}));
        message.insert("apns".to_string(), Value::Object(apns));

        let mut webpush = serde_json::Map::new();
        if let Some(ttl) = notification.ttl_seconds {
            webpush.insert("headers".to_string(), json!({"TTL": ttl.to_string()}));
        }
        if let Some(collapse) = &notification.collapse_key {
            let headers = webpush
                .entry("headers".to_string())
                .or_insert_with(|| json!({}));
            if let Some(object) = headers.as_object_mut() {
                object.insert("Topic".to_string(), Value::String(collapse.clone()));
            }
        }
        if notification.is_visible() {
            let mut rendered = serde_json::Map::new();
            if let Some(title) = &notification.title {
                rendered.insert("title".to_string(), Value::String(title.clone()));
            }
            if let Some(body) = &notification.body {
                rendered.insert("body".to_string(), Value::String(body.clone()));
            }
            if let Some(icon) = &notification.image_url {
                rendered.insert("icon".to_string(), Value::String(icon.clone()));
            }
            webpush.insert("notification".to_string(), Value::Object(rendered));
        }
        message.insert("webpush".to_string(), Value::Object(webpush));

        json!({"message": Value::Object(message)})
    }
}

fn normalize_fcm_result(status: u16, response: &Value) -> PushDeliveryResult {
    if (200..300).contains(&status) {
        return PushDeliveryResult::accepted(
            response
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned),
        );
    }
    let error = response.get("error").unwrap_or(&Value::Null);
    let status_text = error
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("FCM_ERROR")
        .to_string();
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("FCM rejected the message")
        .chars()
        .take(300)
        .collect::<String>();
    let lower = message.to_ascii_lowercase();
    let token_invalid = status == 404
        || (status == 400
            && (lower.contains("registration token") || lower.contains("unregistered")))
        || status_text.eq_ignore_ascii_case("UNREGISTERED")
        || status_text.eq_ignore_ascii_case("NOT_FOUND");
    let retryable = matches!(status, 429 | 500 | 502 | 503 | 504)
        || status_text.eq_ignore_ascii_case("UNAVAILABLE")
        || status_text.eq_ignore_ascii_case("INTERNAL");
    PushDeliveryResult::rejected(
        status_text.chars().take(64).collect::<String>(),
        message,
        retryable,
        token_invalid,
    )
}

#[async_trait]
impl PushProvider for FcmClient {
    fn provider_code(&self) -> &'static str {
        FCM_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "INVALID_ARGUMENT",
                "FCM registration token is required",
                false,
                true,
            ));
        }
        let token = self.token_provider.access_token().await?;
        let body = Self::build_body(request);
        let http_request = HttpRequest::new(HttpMethod::Post, self.send_url())
            .header("authorization", format!("Bearer {}", token.value))
            .json_body(&body)?;
        let response = self.transport.send(http_request).await?;
        let text = response.text_lossy();
        let payload = serde_json::from_str::<Value>(&text).map_err(|_| {
            if (200..300).contains(&response.status) {
                Error::InvalidResponse(format!(
                    "FCM response is not JSON: {}",
                    text.chars().take(160).collect::<String>()
                ))
            } else {
                Error::InvalidResponse(String::new())
            }
        });
        match payload {
            Ok(value) => Ok(normalize_fcm_result(response.status, &value)),
            Err(_) if !(200..300).contains(&response.status) => {
                let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504);
                Ok(PushDeliveryResult::rejected(
                    format!("HTTP_{}", response.status),
                    text.chars().take(300).collect::<String>(),
                    retryable,
                    false,
                ))
            }
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use sdkwork_open_core::{AccessToken, Result as OpenResult};
    use sdkwork_open_push::{PushDeviceType, PushNotification, PushPlatform, PushTarget};

    struct StaticToken;

    #[async_trait]
    impl AccessTokenProvider for StaticToken {
        async fn access_token(&self) -> OpenResult<AccessToken> {
            Ok(AccessToken::new("token-1", 3600))
        }
    }

    #[tokio::test]
    async fn sends_fcm_v1_message_and_maps_name() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"name": "projects/demo/messages/1"}))
            .expect("response");
        let client =
            FcmClient::new_with_token_provider("demo", Arc::new(StaticToken), transport.clone());
        let request = PushSendRequest {
            target: PushTarget {
                token: "device-token".to_string(),
                platform: PushPlatform::Android,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification {
                title: Some("Hello".to_string()),
                body: Some("World".to_string()),
                priority: PushPriority::High,
                ..PushNotification::default()
            },
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
        assert_eq!(
            result.provider_message_id.as_deref(),
            Some("projects/demo/messages/1")
        );
        let sent = transport.last_request().expect("request");
        assert_eq!(
            sent.url,
            "https://fcm.googleapis.com/v1/projects/demo/messages:send"
        );
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "authorization" && value == "Bearer token-1")
        );
    }

    #[tokio::test]
    async fn maps_not_found_to_invalid_token() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(
            404,
            serde_json::to_vec(&json!({"error": {"code": 404, "status": "NOT_FOUND", "message": "Requested entity was not found."}}))
                .expect("json body"),
            "application/json",
        );
        let client = FcmClient::new_with_token_provider("demo", Arc::new(StaticToken), transport);
        let request = PushSendRequest {
            target: PushTarget {
                token: "gone".to_string(),
                platform: PushPlatform::Android,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification::default(),
        };
        let result = client.send(&request).await.expect("send");
        assert!(!result.accepted);
        assert!(result.token_invalid);
        assert_eq!(result.error_code.as_deref(), Some("NOT_FOUND"));
    }
}

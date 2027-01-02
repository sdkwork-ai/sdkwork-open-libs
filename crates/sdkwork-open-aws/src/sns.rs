//! Amazon Simple Notification Service (SNS) mobile push adapter.

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open_core::{HttpMethod, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushPlatform, PushProvider, PushSendRequest};
use serde_json::{Value, json};

use crate::{AwsClient, AwsCredentials, percent};

/// Stable provider code for Amazon SNS.
pub const AWS_SNS_PROVIDER_CODE: &str = "amazon_sns";
/// Default SNS API version.
const SNS_API_VERSION: &str = "2010-03-31";

/// Amazon SNS provider client.
pub struct SnsClient {
    region: String,
    endpoint: String,
    credentials: AwsCredentials,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for SnsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SnsClient")
            .field("region", &self.region)
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

impl SnsClient {
    /// Creates an SNS client for one region.
    #[must_use]
    pub fn new(
        region: impl Into<String>,
        credentials: AwsCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let region = region.into();
        let endpoint = format!("https://sns.{region}.amazonaws.com");
        Self {
            region,
            endpoint,
            credentials,
            transport,
        }
    }

    /// Overrides the SNS endpoint (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into().trim_end_matches('/').to_string();
        self
    }

    fn message_structure(request: &PushSendRequest) -> Value {
        let notification = &request.notification;
        let mut data = serde_json::Map::new();
        for (key, value) in &notification.data {
            data.insert(key.clone(), Value::String(value.clone()));
        }
        let default_payload = json!({
            "title": notification.title,
            "body": notification.body,
            "data": data,
        });
        let mut structure = serde_json::Map::new();
        structure.insert(
            "default".to_string(),
            Value::String(default_payload.to_string()),
        );
        match request.target.platform {
            PushPlatform::Ios | PushPlatform::Ipados | PushPlatform::Macos => {
                let mut aps = serde_json::Map::new();
                if notification.is_visible() {
                    aps.insert(
                        "alert".to_string(),
                        json!({"title": notification.title, "body": notification.body}),
                    );
                }
                if let Some(badge) = notification.badge {
                    aps.insert("badge".to_string(), Value::from(badge));
                }
                if let Some(sound) = &notification.sound {
                    aps.insert("sound".to_string(), Value::String(sound.clone()));
                }
                if notification.silent {
                    aps.insert("content-available".to_string(), Value::from(1));
                }
                let mut payload = serde_json::Map::new();
                payload.insert("aps".to_string(), Value::Object(aps));
                for (key, value) in &notification.data {
                    payload.insert(key.clone(), Value::String(value.clone()));
                }
                structure.insert(
                    "APNS".to_string(),
                    Value::String(Value::Object(payload).to_string()),
                );
            }
            PushPlatform::Android | PushPlatform::HarmonyOs => {
                let mut payload = serde_json::Map::new();
                if notification.is_visible() {
                    payload.insert(
                        "notification".to_string(),
                        json!({"title": notification.title, "body": notification.body}),
                    );
                }
                payload.insert("data".to_string(), Value::Object(data));
                structure.insert(
                    "GCM".to_string(),
                    Value::String(Value::Object(payload).to_string()),
                );
            }
            PushPlatform::Windows => {
                structure.insert(
                    "WNS".to_string(),
                    Value::String(
                        json!({"title": notification.title, "body": notification.body}).to_string(),
                    ),
                );
            }
            PushPlatform::Web | PushPlatform::Other => {}
        }
        Value::Object(structure)
    }

    fn form_body(request: &PushSendRequest) -> String {
        let message = Self::message_structure(request).to_string();
        [
            ("Action", "Publish".to_string()),
            ("Version", SNS_API_VERSION.to_string()),
            ("TargetArn", request.target.token.clone()),
            ("Message", message),
            ("MessageStructure", "json".to_string()),
        ]
        .iter()
        .map(|(key, value)| format!("{}={}", percent(key), percent(value)))
        .collect::<Vec<_>>()
        .join("&")
    }
}

fn xml_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    Some(text[start..end].to_string())
}

#[async_trait]
impl PushProvider for SnsClient {
    fn provider_code(&self) -> &'static str {
        AWS_SNS_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        if request.target.token.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "InvalidParameter",
                "SNS target endpoint ARN is required",
                false,
                true,
            ));
        }
        let client = AwsClient::new(
            "sns",
            &self.region,
            &self.endpoint,
            self.credentials.clone(),
            self.transport.clone(),
        );
        let response = client
            .send(
                HttpMethod::Post,
                "/",
                &[],
                &[(
                    "content-type".to_string(),
                    "application/x-www-form-urlencoded".to_string(),
                )],
                Some(Self::form_body(request).into_bytes()),
            )
            .await?;
        let text = response.text_lossy();
        if (200..300).contains(&response.status) {
            return Ok(PushDeliveryResult::accepted(xml_tag(&text, "MessageId")));
        }
        let code =
            xml_tag(&text, "Code").unwrap_or_else(|| format!("SNS_HTTP_{}", response.status));
        let message =
            xml_tag(&text, "Message").unwrap_or_else(|| text.chars().take(300).collect::<String>());
        let lower = format!("{code} {message}").to_ascii_lowercase();
        let token_invalid = lower.contains("endpointdisabled")
            || lower.contains("endpoint does not exist")
            || lower.contains("invalid parameter: token");
        let retryable =
            matches!(response.status, 429 | 500 | 502 | 503 | 504) || lower.contains("throttling");
        Ok(PushDeliveryResult::rejected(
            code.chars().take(64).collect::<String>(),
            message.chars().take(300).collect::<String>(),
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
    use sdkwork_open_push::{PushDeviceType, PushNotification, PushTarget};

    #[tokio::test]
    async fn publishes_sns_message_json() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(
            200,
            b"<PublishResponse><PublishResult><MessageId>sns-1</MessageId></PublishResult></PublishResponse>".to_vec(),
            "text/xml",
        );
        let client = SnsClient::new(
            "us-east-1",
            AwsCredentials::new("AKIA", "SECRET"),
            transport.clone(),
        );
        let request = PushSendRequest {
            target: PushTarget {
                token: "arn:aws:sns:us-east-1:123:endpoint/APNS/app/device".to_string(),
                platform: PushPlatform::Ios,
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
        assert_eq!(result.provider_message_id.as_deref(), Some("sns-1"));
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.url, "https://sns.us-east-1.amazonaws.com/");
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "authorization"
                    && value.starts_with("AWS4-HMAC-SHA256 "))
        );
        let body = String::from_utf8(sent.body.clone().expect("body")).expect("utf8");
        assert!(body.contains("Action=Publish"));
        assert!(body.contains("MessageStructure=json"));
    }
}

//! Apple Push Notification service provider adapter implementing the
//! provider-neutral cloud push contract.

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushProvider, PushSendRequest};
use serde_json::{Value, json};

use crate::apns::{ApnsEnvironment, apns_jwt_expiry, parse_apns_response};
use crate::jwt::AppleJwtSigner;

/// Stable provider code for APNs.
pub const APNS_PROVIDER_CODE: &str = "apns";

/// APNs client configuration.
#[derive(Clone)]
pub struct ApnsClientConfig {
    /// Apple Developer team id (`iss` claim).
    pub team_id: String,
    /// APNs authentication key id (`kid` header).
    pub key_id: String,
    /// PKCS#8 EC P-256 private key PEM.
    pub private_key_pem: String,
    /// Application bundle/topic identifier (`apns-topic`).
    pub topic: String,
    /// APNs production or sandbox environment.
    pub environment: ApnsEnvironment,
}

impl fmt::Debug for ApnsClientConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ApnsClientConfig")
            .field("team_id", &self.team_id)
            .field("key_id", &self.key_id)
            .field("topic", &self.topic)
            .field("environment", &self.environment)
            .field("has_private_key", &!self.private_key_pem.is_empty())
            .finish()
    }
}

/// APNs provider client using token-based authentication.
pub struct ApnsClient {
    config: ApnsClientConfig,
    signer: AppleJwtSigner,
    transport: Arc<dyn HttpTransport>,
    origin_override: Option<String>,
}

impl fmt::Debug for ApnsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ApnsClient")
            .field("config", &self.config)
            .field("telemetry_origin_override", &self.origin_override)
            .finish_non_exhaustive()
    }
}

impl ApnsClient {
    /// Creates an APNs client.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the private key cannot be parsed.
    pub fn new(config: ApnsClientConfig, transport: Arc<dyn HttpTransport>) -> Result<Self> {
        let signer = AppleJwtSigner::new(config.key_id.clone(), &config.private_key_pem)?;
        Ok(Self {
            config,
            signer,
            transport,
            origin_override: None,
        })
    }

    /// Overrides the APNs origin (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin_override = Some(origin.into().trim_end_matches('/').to_string());
        self
    }

    fn origin(&self) -> &str {
        self.origin_override
            .as_deref()
            .unwrap_or_else(|| self.config.environment.origin())
    }

    fn provider_token(&self) -> Result<String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Crypto(error.to_string()))?
            .as_secs();
        let claims = json!({
            "iss": self.config.team_id,
            "iat": now,
            "exp": apns_jwt_expiry(now),
        });
        self.signer.sign(&claims)
    }

    fn build_payload(request: &PushSendRequest) -> Value {
        let notification = &request.notification;
        let mut aps = serde_json::Map::new();
        if notification.is_visible() {
            let mut alert = serde_json::Map::new();
            if let Some(title) = &notification.title {
                alert.insert("title".to_string(), Value::String(title.clone()));
            }
            if let Some(subtitle) = &notification.subtitle {
                alert.insert("subtitle".to_string(), Value::String(subtitle.clone()));
            }
            if let Some(body) = &notification.body {
                alert.insert("body".to_string(), Value::String(body.clone()));
            }
            aps.insert("alert".to_string(), Value::Object(alert));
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
        if notification.silent {
            aps.insert("content-available".to_string(), Value::from(1));
        }
        if notification.image_url.is_some() {
            aps.insert("mutable-content".to_string(), Value::from(1));
        }
        let mut payload = serde_json::Map::new();
        payload.insert("aps".to_string(), Value::Object(aps));
        for (key, value) in &notification.data {
            payload.insert(key.clone(), Value::String(value.clone()));
        }
        if let Some(image_url) = &notification.image_url {
            payload
                .entry("image_url".to_string())
                .or_insert_with(|| Value::String(image_url.clone()));
        }
        if let Some(click_action) = &notification.click_action {
            payload
                .entry("click_action".to_string())
                .or_insert_with(|| Value::String(click_action.clone()));
        }
        Value::Object(payload)
    }
}

#[async_trait]
impl PushProvider for ApnsClient {
    fn provider_code(&self) -> &'static str {
        APNS_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        let token = request.target.token.trim();
        if token.is_empty() || token.len() > 512 {
            return Ok(PushDeliveryResult::rejected(
                "InvalidDeviceToken",
                "APNs device token is empty or too long",
                false,
                true,
            ));
        }
        let provider_token = self.provider_token()?;
        let payload = Self::build_payload(request);
        let notification = &request.notification;
        let push_type = if notification.silent && !notification.is_visible() {
            "background"
        } else {
            "alert"
        };
        let priority = if matches!(
            notification.priority,
            sdkwork_open_push::PushPriority::High | sdkwork_open_push::PushPriority::Urgent
        ) {
            "10"
        } else {
            "5"
        };
        // APNs has no provider-side scheduling. The messaging service defers
        // scheduled deliveries before calling the adapter.
        let url = format!("{}/3/device/{token}", self.origin());
        let mut builder = HttpRequest::new(HttpMethod::Post, url)
            .header("authorization", format!("bearer {provider_token}"))
            .header("apns-topic", self.config.topic.clone())
            .header("apns-push-type", push_type)
            .header("apns-priority", priority);
        if let Some(ttl) = notification.ttl_seconds {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|error| Error::Crypto(error.to_string()))?
                .as_secs();
            builder = builder.header(
                "apns-expiration",
                now.saturating_add(u64::from(ttl)).to_string(),
            );
        }
        if let Some(collapse_key) = &notification.collapse_key {
            builder = builder.header("apns-collapse-id", collapse_key.clone());
        }
        let request = builder.json_body(&payload)?;
        let response = self.transport.send(request).await?;
        let body = response.text_lossy();
        let outcome = parse_apns_response(
            response.status,
            response.header("apns-id"),
            (!body.is_empty()).then_some(body.as_str()),
        );
        if outcome.accepted {
            return Ok(PushDeliveryResult::accepted(outcome.provider_message_id));
        }
        let reason = outcome
            .error
            .as_deref()
            .and_then(|value| value.strip_prefix("apns delivery failed: "))
            .unwrap_or("APNs rejected the notification");
        Ok(PushDeliveryResult::rejected(
            reason.chars().take(64).collect::<String>(),
            reason.chars().take(300).collect::<String>(),
            matches!(response.status, 429 | 500 | 502 | 503 | 504),
            outcome.token_invalid,
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use p256::ecdsa::SigningKey;
    use p256::pkcs8::{EncodePrivateKey, LineEnding};
    use sdkwork_open_core::test_support::MockTransport;
    use sdkwork_open_push::{PushDeviceType, PushNotification, PushPlatform, PushTarget};

    fn test_key() -> String {
        let signing_key = SigningKey::random(&mut rand::rngs::OsRng);
        signing_key
            .to_pkcs8_pem(LineEnding::LF)
            .expect("pem")
            .to_string()
    }

    #[test]
    fn builds_apns_payload_with_alert_and_custom_data() {
        let mut data = std::collections::BTreeMap::new();
        data.insert("orderId".to_string(), "42".to_string());
        let request = PushSendRequest {
            target: PushTarget {
                token: "device-token".to_string(),
                platform: PushPlatform::Ios,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification {
                title: Some("Order".to_string()),
                body: Some("Paid".to_string()),
                sound: Some("default".to_string()),
                badge: Some(3),
                category: Some("order".to_string()),
                data,
                ..PushNotification::default()
            },
        };
        let payload = ApnsClient::build_payload(&request);
        assert_eq!(payload["aps"]["alert"]["title"], "Order");
        assert_eq!(payload["aps"]["badge"], 3);
        assert_eq!(payload["aps"]["category"], "order");
        assert_eq!(payload["orderId"], "42");
    }

    #[tokio::test]
    async fn sends_apns_notification_with_bearer_token() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, Vec::new(), "application/json");
        let client = ApnsClient::new(
            ApnsClientConfig {
                team_id: "TEAM".to_string(),
                key_id: "KEY".to_string(),
                private_key_pem: test_key(),
                topic: "com.example.app".to_string(),
                environment: ApnsEnvironment::Production,
            },
            transport.clone(),
        )
        .expect("client");
        let request = PushSendRequest {
            target: PushTarget {
                token: "abc123".to_string(),
                platform: PushPlatform::Ios,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification {
                title: Some("Hello".to_string()),
                body: Some("World".to_string()),
                ttl_seconds: Some(60),
                ..PushNotification::default()
            },
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.url, "https://api.push.apple.com/3/device/abc123");
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "authorization" && value.starts_with("bearer "))
        );
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "apns-topic" && value == "com.example.app")
        );
    }

    #[tokio::test]
    async fn maps_gone_response_to_invalid_token() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(
            410,
            br#"{"reason":"Unregistered"}"#.to_vec(),
            "application/json",
        );
        let client = ApnsClient::new(
            ApnsClientConfig {
                team_id: "TEAM".to_string(),
                key_id: "KEY".to_string(),
                private_key_pem: test_key(),
                topic: "com.example.app".to_string(),
                environment: ApnsEnvironment::Sandbox,
            },
            transport,
        )
        .expect("client");
        let request = PushSendRequest {
            target: PushTarget {
                token: "gone".to_string(),
                platform: PushPlatform::Ios,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification::default(),
        };
        let result = client.send(&request).await.expect("send");
        assert!(!result.accepted);
        assert!(result.token_invalid);
        assert_eq!(result.error_code.as_deref(), Some("Unregistered"));
    }
}

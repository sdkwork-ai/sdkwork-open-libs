//! Apple Push Notification service endpoint and protocol helpers.

use std::time::{SystemTime, UNIX_EPOCH};

use sdkwork_open_core::{Error, Result};
use serde_json::{Value, json};

use crate::jwt::AppleJwtSigner;

/// APNs production host.
pub const APNS_PRODUCTION_HOST: &str = "api.push.apple.com";
/// APNs sandbox host.
pub const APNS_SANDBOX_HOST: &str = "api.sandbox.push.apple.com";
/// APNs production origin.
pub const APNS_PRODUCTION_ORIGIN: &str = "https://api.push.apple.com";
/// APNs sandbox origin.
pub const APNS_SANDBOX_ORIGIN: &str = "https://api.sandbox.push.apple.com";
/// APNs provider-token lifetime in seconds (must not exceed one hour).
pub const APNS_JWT_TTL_SECONDS: u64 = 3_500;

/// APNs environment selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApnsEnvironment {
    /// Production APNs host.
    Production,
    /// Development/sandbox APNs host.
    Sandbox,
}

impl ApnsEnvironment {
    /// Chooses the sandbox or production environment.
    #[must_use]
    pub const fn from_sandbox(sandbox: bool) -> Self {
        if sandbox {
            Self::Sandbox
        } else {
            Self::Production
        }
    }

    /// Returns the scheme-less APNs host.
    #[must_use]
    pub const fn host(self) -> &'static str {
        match self {
            Self::Production => APNS_PRODUCTION_HOST,
            Self::Sandbox => APNS_SANDBOX_HOST,
        }
    }

    /// Returns the HTTPS origin.
    #[must_use]
    pub const fn origin(self) -> &'static str {
        match self {
            Self::Production => APNS_PRODUCTION_ORIGIN,
            Self::Sandbox => APNS_SANDBOX_ORIGIN,
        }
    }

    /// Builds the push endpoint for one device token.
    #[must_use]
    pub fn push_url(self, device_token: &str) -> String {
        format!("{}/3/device/{device_token}", self.origin())
    }
}

/// Provider-neutral message passed to the APNs payload builder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApnsMessage {
    /// Optional alert title.
    pub title: Option<String>,
    /// Optional alert body.
    pub body: Option<String>,
    /// Notification category identifier.
    pub category: String,
    /// Optional application payload string.
    pub payload: Option<String>,
    /// Whether to request a content-available silent push.
    pub content_available: bool,
}

/// Builds the APNs JSON payload for one message.
#[must_use]
pub fn apns_payload(message: &ApnsMessage) -> Value {
    json!({
        "aps": {
            "alert": {
                "title": &message.title,
                "body": &message.body,
            },
            "badge": 1,
            "sound": "default",
            "content-available": if message.content_available { 1 } else { 0 },
        },
        "category": &message.category,
        "payload": &message.payload,
    })
}

/// Computes the APNs provider-token expiry timestamp.
#[must_use]
pub const fn apns_jwt_expiry(issued_at: u64) -> u64 {
    issued_at.saturating_add(APNS_JWT_TTL_SECONDS)
}

/// Builds a signed APNs ES256 provider token for an explicit validity window.
///
/// # Errors
///
/// Returns [`Error::Crypto`] when the private key cannot be parsed or signing fails.
pub fn apns_jwt_assertion(
    team_id: &str,
    key_id: &str,
    private_key_pem: &str,
    issued_at: u64,
    expires_at: u64,
) -> Result<String> {
    let signer = AppleJwtSigner::new(key_id, private_key_pem)?;
    let claims = json!({
        "iss": team_id,
        "iat": issued_at,
        "exp": expires_at,
    });
    signer.sign(&claims)
}

/// Builds a signed APNs ES256 provider token valid for the APNs TTL from now.
///
/// # Errors
///
/// Returns crypto, clock, or serialization errors.
pub fn fresh_apns_jwt_assertion(
    team_id: &str,
    key_id: &str,
    private_key_pem: &str,
) -> Result<String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| Error::Crypto(error.to_string()))?
        .as_secs();
    apns_jwt_assertion(team_id, key_id, private_key_pem, now, apns_jwt_expiry(now))
}

/// Normalized outcome of one APNs delivery call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApnsSendOutcome {
    /// Whether APNs accepted the notification.
    pub accepted: bool,
    /// `apns-id` header value when present.
    pub provider_message_id: Option<String>,
    /// Error text when not accepted.
    pub error: Option<String>,
    /// Whether the device token should be considered invalid.
    pub token_invalid: bool,
}

/// Parses an APNs HTTP response from its status, `apns-id` header, and body.
#[must_use]
pub fn parse_apns_response(
    status_code: u16,
    apns_id: Option<&str>,
    body: Option<&str>,
) -> ApnsSendOutcome {
    let provider_message_id = apns_id.map(str::to_owned);
    if (200..300).contains(&status_code) {
        return ApnsSendOutcome {
            accepted: true,
            provider_message_id,
            error: None,
            token_invalid: false,
        };
    }
    let reason = body
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|payload| {
            payload
                .get("reason")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| format!("HTTP {status_code}"));
    let token_invalid = matches!(
        reason.as_str(),
        "BadDeviceToken" | "DeviceTokenNotForTopic" | "Unregistered" | "ExpiredToken"
    ) || status_code == 410;
    ApnsSendOutcome {
        accepted: false,
        provider_message_id,
        error: Some(format!("apns delivery failed: {reason}")),
        token_invalid,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn apns_endpoints_and_urls_are_https() {
        assert!(APNS_PRODUCTION_ORIGIN.starts_with("https://"));
        assert!(APNS_SANDBOX_ORIGIN.starts_with("https://"));
        assert_eq!(
            ApnsEnvironment::from_sandbox(true).push_url("abcdef"),
            "https://api.sandbox.push.apple.com/3/device/abcdef"
        );
        assert_eq!(
            ApnsEnvironment::from_sandbox(false).host(),
            APNS_PRODUCTION_HOST
        );
    }

    #[test]
    fn builds_apns_payload() {
        let message = ApnsMessage {
            title: Some("Hello".to_string()),
            body: Some("World".to_string()),
            category: "message.new".to_string(),
            payload: Some("{\"id\":1}".to_string()),
            content_available: true,
        };
        let payload = apns_payload(&message);
        assert_eq!(payload["aps"]["alert"]["title"], "Hello");
        assert_eq!(payload["aps"]["badge"], 1);
        assert_eq!(payload["aps"]["content-available"], 1);
        assert_eq!(payload["category"], "message.new");
        assert_eq!(payload["payload"], "{\"id\":1}");
    }

    #[test]
    fn parses_apns_responses() {
        let ok = parse_apns_response(200, Some("abc-123"), None);
        assert!(ok.accepted);
        assert_eq!(ok.provider_message_id.as_deref(), Some("abc-123"));
        let gone = parse_apns_response(410, None, Some("{\"reason\":\"Unregistered\"}"));
        assert!(!gone.accepted);
        assert!(gone.token_invalid);
        assert_eq!(
            gone.error.as_deref(),
            Some("apns delivery failed: Unregistered")
        );
        let failed = parse_apns_response(500, None, None);
        assert_eq!(
            failed.error.as_deref(),
            Some("apns delivery failed: HTTP 500")
        );
    }

    #[test]
    fn apns_ttl_and_expiry_are_bounded() {
        let issued_at = 1_700_000_000u64;
        let expires_at = apns_jwt_expiry(issued_at);
        assert_eq!(expires_at.saturating_sub(issued_at), APNS_JWT_TTL_SECONDS);
        assert!(expires_at.saturating_sub(issued_at) <= 3_600);
    }
}

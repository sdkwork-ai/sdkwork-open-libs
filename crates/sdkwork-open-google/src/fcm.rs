//! Firebase Cloud Messaging endpoint helpers, message bodies, and responses.

use sdkwork_open_core::{Error, Result};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::scopes::GOOGLE_FIREBASE_MESSAGING_SCOPE;
use crate::service_account::GoogleServiceAccount;

/// Firebase Cloud Messaging API origin.
pub const FCM_API_ORIGIN: &str = "https://fcm.googleapis.com";
/// Legacy FCM HTTP send endpoint.
pub const FCM_LEGACY_SEND_URL: &str = "https://fcm.googleapis.com/fcm/send";
/// FCM HTTP v1 projects root.
pub const FCM_V1_PROJECTS_ROOT: &str = "https://fcm.googleapis.com/v1/projects";

/// Builds the FCM HTTP v1 send URL for one project id.
#[must_use]
pub fn v1_send_url(project_id: &str) -> String {
    format!("{FCM_V1_PROJECTS_ROOT}/{project_id}/messages:send")
}

/// Provider-neutral device message passed to the FCM body builders.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FcmMessage {
    /// FCM registration token.
    pub device_token: String,
    /// Optional notification title.
    pub title: Option<String>,
    /// Optional notification body.
    pub body: Option<String>,
    /// Notification category or channel identifier.
    pub category: String,
    /// Optional JSON payload string.
    pub payload: Option<String>,
    /// Whether to request a content-available silent push.
    pub content_available: bool,
}

/// Builds an FCM HTTP v1 `messages:send` request body.
#[must_use]
pub fn v1_message_body(message: &FcmMessage) -> Value {
    let mut data = Map::new();
    data.insert(
        "category".to_string(),
        Value::String(message.category.clone()),
    );
    if let Some(payload) = &message.payload {
        data.insert("payload".to_string(), Value::String(payload.clone()));
    }
    let mut body = json!({
        "message": {
            "token": &message.device_token,
            "data": Value::Object(data),
            "android": {
                "priority": "HIGH"
            }
        }
    });
    if message.title.is_some() || message.body.is_some() {
        body["message"]["notification"] = json!({
            "title": &message.title,
            "body": &message.body,
        });
    }
    if message.content_available {
        body["message"]["apns"] = json!({
            "payload": {
                "aps": {
                    "content-available": 1
                }
            }
        });
    }
    body
}

/// Builds a legacy FCM HTTP request body.
#[must_use]
pub fn legacy_message_body(message: &FcmMessage) -> Value {
    let mut data = Map::new();
    data.insert(
        "category".to_string(),
        Value::String(message.category.clone()),
    );
    if let Some(payload) = &message.payload {
        data.insert("payload".to_string(), Value::String(payload.clone()));
    }
    json!({
        "to": &message.device_token,
        "notification": {
            "title": &message.title,
            "body": &message.body,
        },
        "data": Value::Object(data),
        "priority": "high",
        "content_available": message.content_available,
    })
}

/// Normalized outcome of one FCM delivery call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FcmSendOutcome {
    /// Whether FCM accepted the message.
    pub accepted: bool,
    /// Provider message id when returned.
    pub provider_message_id: Option<String>,
    /// Error text when not accepted.
    pub error: Option<String>,
    /// Whether the device token should be considered invalid.
    pub token_invalid: bool,
}

/// Parses an FCM HTTP v1 response.
#[must_use]
pub fn parse_v1_response(status_code: u16, payload: &Value) -> FcmSendOutcome {
    if status_code == 401 || status_code == 403 {
        return FcmSendOutcome {
            accepted: false,
            provider_message_id: None,
            error: Some(format!(
                "fcm v1 authorization failed with HTTP {status_code}"
            )),
            token_invalid: false,
        };
    }
    if status_code == 404 {
        let error = payload
            .get("error")
            .and_then(Value::as_object)
            .and_then(|error| error.get("message"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| Some("fcm v1 device token not found".to_string()));
        return FcmSendOutcome {
            accepted: false,
            provider_message_id: None,
            error,
            token_invalid: true,
        };
    }
    if !(200..300).contains(&status_code) {
        let message = payload
            .get("error")
            .and_then(Value::as_object)
            .and_then(|error| error.get("message"))
            .and_then(Value::as_str)
            .unwrap_or("fcm v1 delivery failed");
        return FcmSendOutcome {
            accepted: false,
            provider_message_id: None,
            error: Some(format!(
                "fcm v1 request failed with HTTP {status_code}: {message}"
            )),
            token_invalid: false,
        };
    }
    FcmSendOutcome {
        accepted: true,
        provider_message_id: payload
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned),
        error: None,
        token_invalid: false,
    }
}

/// Parses a legacy FCM HTTP response.
#[must_use]
pub fn parse_legacy_response(status_code: u16, payload: &Value) -> FcmSendOutcome {
    if status_code == 401 || status_code == 403 {
        return FcmSendOutcome {
            accepted: false,
            provider_message_id: None,
            error: Some(format!("fcm authorization failed with HTTP {status_code}")),
            token_invalid: false,
        };
    }
    if !(200..300).contains(&status_code) {
        return FcmSendOutcome {
            accepted: false,
            provider_message_id: None,
            error: Some(format!(
                "fcm request failed with HTTP {status_code}: {payload}"
            )),
            token_invalid: false,
        };
    }
    let success = payload.get("success").and_then(Value::as_i64).unwrap_or(0);
    if success == 1 {
        let message_id = payload
            .get("message_id")
            .and_then(|value| {
                value
                    .as_u64()
                    .map(|id| id.to_string())
                    .or_else(|| value.as_str().map(str::to_owned))
            })
            .or_else(|| {
                payload
                    .get("multicast_id")
                    .and_then(Value::as_u64)
                    .map(|value| value.to_string())
            });
        return FcmSendOutcome {
            accepted: true,
            provider_message_id: message_id,
            error: None,
            token_invalid: false,
        };
    }
    let failure = payload
        .get("results")
        .and_then(Value::as_array)
        .and_then(|results| results.first())
        .cloned()
        .unwrap_or_else(|| payload.clone());
    let error = failure
        .get("error")
        .and_then(Value::as_str)
        .unwrap_or("fcm delivery failed")
        .to_owned();
    let token_invalid = matches!(
        error.as_str(),
        "InvalidRegistration" | "NotRegistered" | "MismatchSenderId"
    );
    FcmSendOutcome {
        accepted: false,
        provider_message_id: None,
        error: Some(error),
        token_invalid,
    }
}

/// Firebase service-account JSON fields needed for FCM OAuth assertions.
#[derive(Debug, Clone, Deserialize)]
pub struct FcmServiceAccount {
    /// Service account client email.
    #[serde(rename = "client_email")]
    pub client_email: String,
    /// RSA private key PEM.
    #[serde(rename = "private_key")]
    pub private_key: String,
    /// OAuth token endpoint.
    #[serde(rename = "token_uri")]
    pub token_uri: String,
}

impl FcmServiceAccount {
    /// Parses Firebase service-account JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] when the JSON cannot be parsed.
    pub fn from_json(raw: &str) -> Result<Self> {
        serde_json::from_str(raw)
            .map_err(|error| Error::Config(format!("invalid FCM service account JSON: {error}")))
    }

    fn google_account(&self) -> Result<GoogleServiceAccount> {
        let account = GoogleServiceAccount::new(
            self.client_email.clone(),
            self.private_key.clone(),
            &[GOOGLE_FIREBASE_MESSAGING_SCOPE],
        )?
        .with_token_uri(self.token_uri.clone())
        .with_subject(self.client_email.clone());
        Ok(account)
    }

    /// Builds a signed FCM OAuth JWT assertion for a fixed validity window.
    ///
    /// # Errors
    ///
    /// Returns crypto or serialization errors.
    pub fn jwt_assertion(&self, issued_at: i64, expires_at: i64) -> Result<String> {
        self.google_account()?.jwt_assertion(issued_at, expires_at)
    }

    /// Builds a signed FCM OAuth JWT assertion valid for one hour.
    ///
    /// # Errors
    ///
    /// Returns crypto, clock, or serialization errors.
    pub fn fresh_jwt_assertion(&self) -> Result<String> {
        self.google_account()?.fresh_jwt_assertion()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn fcm_endpoints_are_https_and_build_project_urls() {
        assert!(FCM_API_ORIGIN.starts_with("https://"));
        assert!(FCM_LEGACY_SEND_URL.starts_with(FCM_API_ORIGIN));
        assert!(FCM_V1_PROJECTS_ROOT.starts_with(FCM_API_ORIGIN));
        assert_eq!(
            v1_send_url("demo-project"),
            "https://fcm.googleapis.com/v1/projects/demo-project/messages:send"
        );
    }

    #[test]
    fn builds_v1_and_legacy_message_bodies() {
        let message = FcmMessage {
            device_token: "device-1".to_string(),
            title: Some("Title".to_string()),
            body: Some("Body".to_string()),
            category: "chat".to_string(),
            payload: Some("{\"id\":1}".to_string()),
            content_available: true,
        };
        let v1 = v1_message_body(&message);
        assert_eq!(v1["message"]["token"], "device-1");
        assert_eq!(v1["message"]["android"]["priority"], "HIGH");
        assert_eq!(v1["message"]["notification"]["title"], "Title");
        assert_eq!(v1["message"]["data"]["category"], "chat");
        assert_eq!(
            v1["message"]["apns"]["payload"]["aps"]["content-available"],
            1
        );
        let legacy = legacy_message_body(&message);
        assert_eq!(legacy["to"], "device-1");
        assert_eq!(legacy["priority"], "high");
        assert_eq!(legacy["data"]["payload"], "{\"id\":1}");
    }

    #[test]
    fn parses_v1_responses() {
        let ok = parse_v1_response(200, &json!({"name": "projects/p/messages/1"}));
        assert!(ok.accepted);
        assert_eq!(
            ok.provider_message_id.as_deref(),
            Some("projects/p/messages/1")
        );
        let not_found = parse_v1_response(404, &json!({"error": {"message": "not found"}}));
        assert!(!not_found.accepted);
        assert!(not_found.token_invalid);
        assert_eq!(not_found.error.as_deref(), Some("not found"));
        let denied = parse_v1_response(401, &json!({}));
        assert!(denied.error.as_deref().unwrap_or("").contains("401"));
    }

    #[test]
    fn parses_legacy_responses() {
        let ok = parse_legacy_response(200, &json!({"success": 1, "message_id": 42}));
        assert!(ok.accepted);
        assert_eq!(ok.provider_message_id.as_deref(), Some("42"));
        let invalid = parse_legacy_response(
            200,
            &json!({"success": 0, "results": [{"error": "NotRegistered"}]}),
        );
        assert!(!invalid.accepted);
        assert!(invalid.token_invalid);
        assert_eq!(invalid.error.as_deref(), Some("NotRegistered"));
    }

    #[test]
    fn parses_fcm_service_account_json() {
        let account = FcmServiceAccount::from_json(
            "{\"client_email\":\"a@b.iam.gserviceaccount.com\",\"private_key\":\"pem\",\"token_uri\":\"https://oauth2.googleapis.com/token\"}",
        )
        .expect("account");
        assert_eq!(account.client_email, "a@b.iam.gserviceaccount.com");
        assert_eq!(account.token_uri, "https://oauth2.googleapis.com/token");
        assert!(FcmServiceAccount::from_json("{not-json").is_err());
    }
}

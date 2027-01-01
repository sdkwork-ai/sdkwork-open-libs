//! Meta webhook signature and challenge verification.

use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{Error, Result};
use sha2::Sha256;

/// Verifies `X-Hub-Signature-256` (`sha256=<hex>`) against the raw request body.
#[must_use]
pub fn verify_webhook_signature(app_secret: &str, body: &[u8], signature_header: &str) -> bool {
    let Some(expected_hex) = signature_header.strip_prefix("sha256=") else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(app_secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    let expected = hex::encode(mac.finalize().into_bytes());
    expected.eq_ignore_ascii_case(expected_hex)
}

/// Verifies the Meta webhook subscription challenge.
///
/// # Errors
///
/// Returns [`Error::Signature`] when the mode/token do not match.
pub fn verify_webhook_challenge(
    mode: &str,
    token: &str,
    challenge: &str,
    verify_token: &str,
) -> Result<String> {
    if mode != "subscribe" || token != verify_token {
        return Err(Error::Signature);
    }
    Ok(challenge.to_string())
}
/// Parsed Meta webhook envelope.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MetaWebhook {
    /// Object type (`page`, `instagram`, `whatsapp_business_account`, ...).
    #[serde(default)]
    pub object: String,
    /// Entry list.
    #[serde(default)]
    pub entry: Vec<MetaWebhookEntry>,
}

/// One webhook entry.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MetaWebhookEntry {
    /// Page/account id.
    #[serde(default)]
    pub id: String,
    /// Event timestamp.
    #[serde(default)]
    pub time: i64,
    /// Change notifications.
    #[serde(default)]
    pub changes: Option<Vec<serde_json::Value>>,
    /// Messenger messaging events.
    #[serde(default)]
    pub messaging: Option<Vec<serde_json::Value>>,
    /// Standby messaging events.
    #[serde(default)]
    pub standby: Option<Vec<serde_json::Value>>,
}

/// Parses a webhook JSON body into a typed envelope.
///
/// # Errors
///
/// Returns [`Error::InvalidResponse`] for malformed JSON.
pub fn parse_webhook(body: &str) -> Result<MetaWebhook> {
    serde_json::from_str(body)
        .map_err(|error| Error::InvalidResponse(format!("Meta webhook is not valid JSON: {error}")))
}

/// Verifies the webhook signature and parses the body.
///
/// # Errors
///
/// Returns [`Error::Signature`] when verification fails or [`Error::InvalidResponse`] for malformed JSON.
pub fn parse_verified_webhook(
    app_secret: &str,
    body: &str,
    signature_header: &str,
) -> Result<MetaWebhook> {
    if !verify_webhook_signature(app_secret, body.as_bytes(), signature_header) {
        return Err(Error::Signature);
    }
    parse_webhook(body)
}

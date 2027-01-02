//! LiveKit webhook signature verification.

use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use hmac::{Hmac, Mac as _};
use sdkwork_open_core::webhook;
use sdkwork_open_core::{Error, Result};
use serde_json::Value;
use sha2::{Digest as _, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// Strips a leading `Bearer` scheme from a webhook signature header.
#[must_use]
pub fn strip_bearer_prefix(signature: &str) -> &str {
    signature
        .strip_prefix("Bearer ")
        .or_else(|| signature.strip_prefix("bearer "))
        .unwrap_or(signature)
        .trim()
}

/// Verifies a LiveKit webhook signature.
///
/// Official LiveKit webhooks carry a short-lived HS256 JWT in the
/// `Authorization` header whose `sha256` claim holds the Base64 SHA-256 digest
/// of the raw request body. Legacy shared-secret HMAC body signatures are also
/// accepted for custom relays and fixtures.
///
/// # Errors
///
/// Returns [`sdkwork_open_core::Error::Signature`] when the signature is
/// missing, malformed, expired, or does not match the payload.
pub fn verify_webhook_signature(secret: &str, payload: &[u8], signature: &str) -> Result<()> {
    let token = strip_bearer_prefix(signature);
    if token.split('.').count() == 3 {
        return verify_livekit_webhook_jwt(secret, payload, token);
    }
    sdkwork_open_core::webhook::verify_hmac_sha256_payload(secret, payload, token)
}

fn verify_livekit_webhook_jwt(secret: &str, payload: &[u8], token: &str) -> Result<()> {
    if secret.trim().is_empty() {
        return Err(Error::Signature);
    }
    let mut parts = token.split('.');
    let header_segment = parts.next().ok_or(Error::Signature)?;
    let payload_segment = parts.next().ok_or(Error::Signature)?;
    let signature_segment = parts.next().ok_or(Error::Signature)?;
    if parts.next().is_some() {
        return Err(Error::Signature);
    }

    let header_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(header_segment)
        .map_err(|_| Error::Signature)?;
    let header: Value = serde_json::from_slice(&header_bytes).map_err(|_| Error::Signature)?;
    if header.get("alg").and_then(Value::as_str) != Some("HS256") {
        return Err(Error::Signature);
    }

    let signing_input = format!("{header_segment}.{payload_segment}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| Error::Signature)?;
    mac.update(signing_input.as_bytes());
    let expected_signature = mac.finalize().into_bytes();
    let provided_signature = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(signature_segment)
        .map_err(|_| Error::Signature)?;
    if !constant_time_eq(provided_signature.as_slice(), expected_signature.as_slice()) {
        return Err(Error::Signature);
    }

    let claims_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload_segment)
        .map_err(|_| Error::Signature)?;
    let claims: Value = serde_json::from_slice(&claims_bytes).map_err(|_| Error::Signature)?;
    if claims
        .get("iss")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
    {
        return Err(Error::Signature);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    if let Some(expired_at) = claims.get("exp").and_then(claim_timestamp_seconds)
        && now > expired_at.saturating_add(60)
    {
        return Err(Error::Signature);
    }
    if let Some(not_before) = claims.get("nbf").and_then(claim_timestamp_seconds)
        && not_before > now.saturating_add(60)
    {
        return Err(Error::Signature);
    }

    let claimed_digest = claims
        .get("sha256")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(Error::Signature)?;
    let expected_digest = Sha256::digest(payload);
    let provided_digest = base64::engine::general_purpose::STANDARD
        .decode(claimed_digest)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(claimed_digest))
        .map_err(|_| Error::Signature)?;
    if !constant_time_eq(provided_digest.as_slice(), expected_digest.as_slice()) {
        return Err(Error::Signature);
    }
    Ok(())
}

fn claim_timestamp_seconds(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_u64().and_then(|value| i64::try_from(value).ok()))
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (left_byte, right_byte) in left.iter().zip(right.iter()) {
        diff |= left_byte ^ right_byte;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    fn sign_jwt(secret: &str, payload: &[u8], expires_at: i64) -> String {
        let header = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::json!({ "alg": "HS256", "typ": "JWT" }).to_string());
        let digest = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(payload));
        let claims = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(
            serde_json::json!({
                "iss": "API_PROFILE_KEY",
                "nbf": 1_700_000_000_i64,
                "exp": expires_at,
                "sha256": digest,
            })
            .to_string(),
        );
        let signing_input = format!("{header}.{claims}");
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
        mac.update(signing_input.as_bytes());
        let signature =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        format!("{signing_input}.{signature}")
    }

    #[test]
    fn verifies_official_livekit_jwt_webhook_and_rejects_tampering() {
        let secret = "livekit-api-secret";
        let payload = b"{\"event\":\"participant_joined\"}";
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0);
        let token = sign_jwt(secret, payload, now + 300);
        verify_webhook_signature(secret, payload, &format!("Bearer {token}"))
            .expect("official jwt webhook");
        verify_webhook_signature(secret, payload, &token).expect("raw jwt webhook");
        assert!(
            verify_webhook_signature(secret, b"{\"event\":\"room_finished\"}", &token).is_err()
        );
        assert!(verify_webhook_signature("wrong-secret", payload, &token).is_err());
    }

    #[test]
    fn rejects_expired_livekit_jwt_webhook() {
        let secret = "livekit-api-secret";
        let payload = b"{\"event\":\"room_finished\"}";
        let token = sign_jwt(secret, payload, 1_700_000_000);
        assert!(verify_webhook_signature(secret, payload, &format!("Bearer {token}")).is_err());
    }

    #[test]
    fn accepts_legacy_bearer_and_raw_hmac_signatures_but_rejects_tampering() {
        let secret = "livekit-secret";
        let payload = b"livekit-webhook";
        let signature = sdkwork_open_core::webhook::sign_hmac_sha256_hex(secret, payload);
        verify_webhook_signature(secret, payload, &signature).expect("raw");
        verify_webhook_signature(secret, payload, &format!("Bearer {signature}")).expect("bearer");
        assert!(verify_webhook_signature(secret, b"tampered", &signature).is_err());
    }
}

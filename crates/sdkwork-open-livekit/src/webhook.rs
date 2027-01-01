//! LiveKit webhook signature verification.

use sdkwork_open_core::Result;
use sdkwork_open_core::webhook;

/// Strips a leading `Bearer` authorization scheme from a signature header.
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
/// LiveKit sends an HMAC-SHA256 digest in its authorization header, optionally
/// prefixed with a `Bearer` scheme. The digest accepts the shared webhook
/// signature formats (hex, Base64, and an optional `sha256=` prefix).
///
/// # Errors
///
/// Returns [`sdkwork_open_core::Error::Signature`] when the signature is missing,
/// malformed, or does not match the payload.
pub fn verify_webhook_signature(secret: &str, payload: &[u8], signature: &str) -> Result<()> {
    webhook::verify_hmac_sha256_payload(secret, payload, strip_bearer_prefix(signature))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn accepts_bearer_and_raw_signatures_but_rejects_tampering() {
        let secret = "livekit-secret";
        let payload = b"livekit-webhook";
        let signature = webhook::sign_hmac_sha256_hex(secret, payload);
        verify_webhook_signature(secret, payload, &signature).expect("raw");
        verify_webhook_signature(secret, payload, &format!("Bearer {signature}")).expect("bearer");
        assert!(verify_webhook_signature(secret, b"tampered", &signature).is_err());
    }
}

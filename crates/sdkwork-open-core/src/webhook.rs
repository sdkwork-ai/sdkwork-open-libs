//! Shared HMAC-SHA256 webhook signing and verification helpers.

use base64::Engine as _;
use hmac::{Hmac, Mac as _};
use sha2::Sha256;

use crate::{Error, Result};

type HmacSha256 = Hmac<Sha256>;

/// Computes the lowercase hexadecimal HMAC-SHA256 of a webhook payload.
#[must_use]
pub fn sign_hmac_sha256_hex(secret: &str, payload: &[u8]) -> String {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return String::new();
    };
    mac.update(payload);
    hex::encode(mac.finalize().into_bytes())
}

/// Verifies an HMAC-SHA256 webhook signature.
///
/// Accepts lowercase or uppercase hexadecimal digests, standard Base64 digests,
/// and an optional `sha256=` or `SHA256=` prefix. The comparison is
/// constant-time over the decoded digest bytes.
///
/// # Errors
///
/// Returns [`Error::Signature`] when the signature is empty, malformed, or
/// does not match the payload.
pub fn verify_hmac_sha256_payload(secret: &str, payload: &[u8], signature: &str) -> Result<()> {
    let signature = signature.trim();
    if signature.is_empty() {
        return Err(Error::Signature);
    }
    let expected_hex = sign_hmac_sha256_hex(secret, payload);
    let normalized = signature
        .strip_prefix("sha256=")
        .or_else(|| signature.strip_prefix("SHA256="))
        .unwrap_or(signature)
        .trim();
    if constant_time_eq(normalized.as_bytes(), expected_hex.as_bytes()) {
        return Ok(());
    }
    let expected = hex::decode(&expected_hex).map_err(|_| Error::Signature)?;
    if let Ok(provided) = hex::decode(normalized) {
        if constant_time_eq(provided.as_slice(), expected.as_slice()) {
            return Ok(());
        }
    }
    if let Ok(provided) = base64::engine::general_purpose::STANDARD.decode(normalized) {
        if constant_time_eq(provided.as_slice(), expected.as_slice()) {
            return Ok(());
        }
    }
    Err(Error::Signature)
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

    #[test]
    fn signs_and_verifies_hex_base64_and_prefixed_digests() {
        let secret = "webhook-secret";
        let payload = b"{\"event\":\"room_started\"}";
        let hex_signature = sign_hmac_sha256_hex(secret, payload);
        verify_hmac_sha256_payload(secret, payload, &hex_signature).expect("hex");
        verify_hmac_sha256_payload(secret, payload, &format!("sha256={hex_signature}"))
            .expect("prefixed");
        let digest = hex::decode(hex_signature).expect("digest");
        let base64_signature = base64::engine::general_purpose::STANDARD.encode(digest);
        verify_hmac_sha256_payload(secret, payload, &base64_signature).expect("base64");
    }

    #[test]
    fn rejects_tampered_or_empty_signatures() {
        let secret = "webhook-secret";
        let payload = b"payload";
        let signature = sign_hmac_sha256_hex(secret, payload);
        assert!(verify_hmac_sha256_payload(secret, b"tampered", &signature).is_err());
        assert!(verify_hmac_sha256_payload(secret, payload, " ").is_err());
        assert!(verify_hmac_sha256_payload(secret, payload, "not-a-signature").is_err());
    }
}

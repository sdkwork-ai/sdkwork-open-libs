//! Apple ES256 JWT signing and unverified payload decoding.

use std::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use p256::ecdsa::SigningKey;
use p256::ecdsa::signature::Signer;
use p256::pkcs8::DecodePrivateKey;
use sdkwork_open_core::{Error, Result};
use serde_json::Value;

/// Apple ES256 JWT signer.
#[derive(Clone)]
pub struct AppleJwtSigner {
    key_id: String,
    signing_key: SigningKey,
}

impl fmt::Debug for AppleJwtSigner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppleJwtSigner")
            .field("key_id", &self.key_id)
            .finish_non_exhaustive()
    }
}

impl AppleJwtSigner {
    /// Parses a PKCS#8 EC private key PEM (`.p8`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the key cannot be parsed.
    pub fn new(key_id: impl Into<String>, private_key_pem: &str) -> Result<Self> {
        let signing_key = SigningKey::from_pkcs8_pem(private_key_pem)
            .map_err(|error| Error::Crypto(format!("invalid Apple private key: {error}")))?;
        Ok(Self {
            key_id: key_id.into(),
            signing_key,
        })
    }

    /// Signs a header + claims payload as an ES256 JWT.
    ///
    /// # Errors
    ///
    /// Returns serialization errors when claims cannot be encoded.
    pub fn sign(&self, claims: &Value) -> Result<String> {
        let header = serde_json::json!({
            "alg": "ES256",
            "kid": self.key_id,
            "typ": "JWT",
        });
        let header = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?);
        let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims)?);
        let signing_input = format!("{header}.{payload}");
        let signature: p256::ecdsa::Signature = self.signing_key.sign(signing_input.as_bytes());
        let signature = URL_SAFE_NO_PAD.encode(signature.to_bytes());
        Ok(format!("{signing_input}.{signature}"))
    }
}

/// Decodes the payload segment of a JWS/JWT without verifying it.
///
/// This is intended for diagnostics and for payloads verified by an external Tink/Apple library.
/// Never use it to trust an untrusted token.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for malformed tokens or serialization errors.
pub fn decode_jws_payload_unverified(jws: &str) -> Result<Value> {
    let payload = jws
        .split('.')
        .nth(1)
        .ok_or_else(|| Error::InvalidInput("JWS is missing a payload segment".to_string()))?;
    let bytes = URL_SAFE_NO_PAD.decode(payload)?;
    serde_json::from_slice(&bytes).map_err(Error::from)
}

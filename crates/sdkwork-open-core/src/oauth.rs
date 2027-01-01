//! OAuth 2.0 PKCE helpers shared by open-platform clients.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng as _;
use rand::RngCore;
use rand::distributions::Alphanumeric;
use sha2::{Digest, Sha256};

/// A PKCE verifier/challenge pair (S256).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PkcePair {
    /// Random code verifier.
    pub verifier: String,
    /// S256 code challenge.
    pub challenge: String,
}

/// Generates a random 43-character PKCE verifier and its S256 challenge.
#[must_use]
pub fn generate_pkce() -> PkcePair {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    let verifier = URL_SAFE_NO_PAD.encode(bytes);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    PkcePair {
        verifier,
        challenge,
    }
}

/// Generates a random alphanumeric nonce string.
#[must_use]
pub fn generate_nonce(length: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

/// Computes the S256 challenge for an existing verifier (RFC 7636).
#[must_use]
pub fn s256_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s256_challenge_matches_rfc7636_vector() {
        let challenge = s256_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn generated_pkce_pair_is_consistent() {
        let pair = generate_pkce();
        assert_eq!(pair.challenge, s256_challenge(&pair.verifier));
        assert_eq!(pair.verifier.len(), 43);
    }
}

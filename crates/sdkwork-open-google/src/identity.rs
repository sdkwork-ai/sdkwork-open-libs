//! Google ID token signature and claim validation via the public JWKS endpoint.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rsa::pkcs1v15::{Signature as RsaSignature, VerifyingKey};
use rsa::signature::Verifier;
use rsa::{BigUint, RsaPublicKey};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;

/// Default Google OIDC JWKS endpoint.
pub const GOOGLE_JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";

/// Validated Google ID token claims.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GoogleIdTokenClaims {
    /// Subject (Google user id).
    #[serde(default)]
    pub sub: String,
    /// Audience.
    #[serde(default)]
    pub aud: Value,
    /// Issuer.
    #[serde(default)]
    pub iss: String,
    /// Expiry (Unix seconds).
    #[serde(default)]
    pub exp: i64,
    /// Issued at (Unix seconds).
    #[serde(default)]
    pub iat: i64,
    /// Payer email.
    #[serde(default)]
    pub email: Option<String>,
    /// Whether the email is verified.
    #[serde(default)]
    pub email_verified: Option<bool>,
    /// Display name.
    #[serde(default)]
    pub name: Option<String>,
    /// Given name.
    #[serde(default)]
    pub given_name: Option<String>,
    /// Family name.
    #[serde(default)]
    pub family_name: Option<String>,
    /// Avatar URL.
    #[serde(default)]
    pub picture: Option<String>,
    /// Nonce echoed by Google.
    #[serde(default)]
    pub nonce: Option<String>,
}

/// Google ID token verifier.
#[derive(Clone)]
pub struct GoogleIdTokenVerifier {
    client_id: String,
    jwks_url: String,
    transport: Arc<dyn HttpTransport>,
}

impl std::fmt::Debug for GoogleIdTokenVerifier {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GoogleIdTokenVerifier")
            .field("client_id", &self.client_id)
            .field("jwks_url", &self.jwks_url)
            .finish_non_exhaustive()
    }
}

impl GoogleIdTokenVerifier {
    /// Creates a verifier for tokens issued for `client_id`.
    #[must_use]
    pub fn new(client_id: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            client_id: client_id.into(),
            jwks_url: GOOGLE_JWKS_URL.to_string(),
            transport,
        }
    }

    /// Replaces the JWKS URL (for tests or private proxies).
    #[must_use]
    pub fn with_jwks_url(mut self, jwks_url: impl Into<String>) -> Self {
        self.jwks_url = jwks_url.into();
        self
    }

    /// Verifies the RS256 signature and validates `iss`, `aud`, and `exp`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] for a bad signature/key, [`Error::Provider`] for JWKS errors,
    /// or [`Error::InvalidInput`] for malformed/expired/audience-mismatched tokens.
    pub async fn verify(&self, id_token: &str) -> Result<GoogleIdTokenClaims> {
        let mut parts = id_token.split('.');
        let header_part = parts
            .next()
            .ok_or_else(|| Error::InvalidInput("ID token is missing a header".to_string()))?;
        let payload_part = parts
            .next()
            .ok_or_else(|| Error::InvalidInput("ID token is missing a payload".to_string()))?;
        let signature_part = parts
            .next()
            .ok_or_else(|| Error::InvalidInput("ID token is missing a signature".to_string()))?;
        if parts.next().is_some() {
            return Err(Error::InvalidInput(
                "ID token has too many segments".to_string(),
            ));
        }
        let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(header_part)?)?;
        let algorithm = header
            .get("alg")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if algorithm != "RS256" {
            return Err(Error::InvalidInput(
                "Google ID token must use RS256".to_string(),
            ));
        }
        let kid = header
            .get("kid")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidInput("ID token header has no kid".to_string()))?;
        let key = self.fetch_key(kid).await?;
        let signature_bytes = URL_SAFE_NO_PAD.decode(signature_part)?;
        let signature =
            RsaSignature::try_from(signature_bytes.as_slice()).map_err(|_| Error::Signature)?;
        VerifyingKey::<Sha256>::new(key)
            .verify(
                format!("{header_part}.{payload_part}").as_bytes(),
                &signature,
            )
            .map_err(|_| Error::Signature)?;
        let claims: GoogleIdTokenClaims =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload_part)?)?;
        let issuer_ok =
            claims.iss == "accounts.google.com" || claims.iss == "https://accounts.google.com";
        if !issuer_ok {
            return Err(Error::InvalidInput(
                "ID token issuer is not Google".to_string(),
            ));
        }
        let audience_ok = match &claims.aud {
            Value::String(value) => value == &self.client_id,
            Value::Array(values) => values
                .iter()
                .any(|value| value.as_str() == Some(self.client_id.as_str())),
            _ => false,
        };
        if !audience_ok {
            return Err(Error::InvalidInput(
                "ID token audience does not include the client id".to_string(),
            ));
        }
        let now = i64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|error| Error::Crypto(error.to_string()))?
                .as_secs(),
        )
        .map_err(|_| Error::Crypto("system time out of range".to_string()))?;
        if claims.exp <= now {
            return Err(Error::InvalidInput("ID token is expired".to_string()));
        }
        Ok(claims)
    }

    async fn fetch_key(&self, kid: &str) -> Result<RsaPublicKey> {
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Get, &self.jwks_url)
                    .header("Accept", "application/json"),
            )
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "JWKS_HTTP_ERROR".to_string(),
                message: response.text_lossy().chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        let value: Value = serde_json::from_slice(&response.body)?;
        let keys = value
            .get("keys")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::InvalidResponse("JWKS response has no keys".to_string()))?;
        let key = keys
            .iter()
            .find(|key| key.get("kid").and_then(Value::as_str) == Some(kid))
            .ok_or(Error::Signature)?;
        let modulus = key
            .get("n")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidResponse("JWKS key has no n".to_string()))?;
        let exponent = key
            .get("e")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidResponse("JWKS key has no e".to_string()))?;
        let n = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(modulus)?);
        let e = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(exponent)?);
        RsaPublicKey::new(n, e).map_err(|error| Error::Crypto(error.to_string()))
    }
}

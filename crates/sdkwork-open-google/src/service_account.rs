//! Google service-account JWT signing and access-token provider.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rsa::RsaPrivateKey;
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs1v15::SigningKey;
use rsa::pkcs8::DecodePrivateKey;
use rsa::signature::{SignatureEncoding, Signer};
use sdkwork_open_core::{
    AccessToken, AccessTokenProvider, Error, HttpMethod, HttpRequest, HttpTransport, Result,
};
use serde_json::json;
use sha2::Sha256;
use tokio::sync::Mutex;
use url::form_urlencoded;

use crate::oauth::GoogleToken;

const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const JWT_BEARER_GRANT: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";

/// Builds the `application/x-www-form-urlencoded` token-request body for a
/// service-account JWT assertion.
#[must_use]
pub fn jwt_bearer_token_form(assertion: &str) -> String {
    form_urlencoded::Serializer::new(String::new())
        .append_pair("grant_type", JWT_BEARER_GRANT)
        .append_pair("assertion", assertion)
        .finish()
}

/// Parses a Google OAuth token response into a [`GoogleToken`].
///
/// # Errors
///
/// Returns serialization errors or [`Error::InvalidResponse`] when the payload does not
/// carry an access token.
pub fn parse_google_token_response(value: &serde_json::Value) -> Result<GoogleToken> {
    let token: GoogleToken = serde_json::from_value(value.clone())?;
    if token.access_token.is_empty() {
        return Err(Error::InvalidResponse(
            "Google token response did not contain access_token".to_string(),
        ));
    }
    Ok(token)
}

/// Google service account.
#[derive(Clone)]
pub struct GoogleServiceAccount {
    /// Service account email (`client_email`).
    pub client_email: String,
    /// RSA private key PEM.
    pub private_key_pem: String,
    /// OAuth scopes.
    pub scopes: Vec<String>,
    /// Optional delegated user subject.
    pub subject: Option<String>,
    /// Token endpoint.
    pub token_uri: String,
    key: Arc<RsaPrivateKey>,
}

impl fmt::Debug for GoogleServiceAccount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GoogleServiceAccount")
            .field("client_email", &self.client_email)
            .field("scopes", &self.scopes)
            .field("subject", &self.subject)
            .field("token_uri", &self.token_uri)
            .finish_non_exhaustive()
    }
}

impl GoogleServiceAccount {
    /// Creates a service account from its email, private key PEM, and scopes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the private key cannot be parsed.
    pub fn new(
        client_email: impl Into<String>,
        private_key_pem: impl Into<String>,
        scopes: &[&str],
    ) -> Result<Self> {
        let private_key_pem = private_key_pem.into();
        let key = RsaPrivateKey::from_pkcs8_pem(&private_key_pem)
            .or_else(|_| RsaPrivateKey::from_pkcs1_pem(&private_key_pem))
            .map_err(|error| Error::Crypto(format!("invalid service account key: {error}")))?;
        Ok(Self {
            client_email: client_email.into(),
            private_key_pem,
            scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
            subject: None,
            token_uri: GOOGLE_TOKEN_URL.to_string(),
            key: Arc::new(key),
        })
    }

    /// Sets the delegated subject.
    #[must_use]
    pub fn with_subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Replaces the token endpoint.
    #[must_use]
    pub fn with_token_uri(mut self, token_uri: impl Into<String>) -> Self {
        self.token_uri = token_uri.into();
        self
    }

    /// Builds a signed RS256 JWT assertion.
    ///
    /// # Errors
    ///
    /// Returns crypto or serialization errors.
    pub fn jwt_assertion(&self, issued_at: i64, expires_at: i64) -> Result<String> {
        let header = json!({ "alg": "RS256", "typ": "JWT" });
        let mut claims = json!({
            "iss": self.client_email,
            "scope": self.scopes.join(" "),
            "aud": self.token_uri,
            "iat": issued_at,
            "exp": expires_at,
        });
        if let Some(subject) = &self.subject {
            if let Some(object) = claims.as_object_mut() {
                object.insert(
                    "sub".to_string(),
                    serde_json::Value::String(subject.clone()),
                );
            }
        }
        let header = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?);
        let claims = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims)?);
        let signing_input = format!("{header}.{claims}");
        let signing_key = SigningKey::<Sha256>::new((*self.key).clone());
        let signature = signing_key.sign(signing_input.as_bytes());
        let signature = URL_SAFE_NO_PAD.encode(signature.to_bytes());
        Ok(format!("{signing_input}.{signature}"))
    }

    /// Builds a signed JWT assertion valid for one hour from now.
    ///
    /// # Errors
    ///
    /// Returns crypto, clock, or serialization errors.
    pub fn fresh_jwt_assertion(&self) -> Result<String> {
        let now = i64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|error| Error::Crypto(error.to_string()))?
                .as_secs(),
        )
        .map_err(|_| Error::Crypto("system time out of range".to_string()))?;
        self.jwt_assertion(now, now + 3600)
    }
}

#[derive(Clone, Debug)]
struct CachedToken {
    value: String,
    expires_at: Instant,
}

/// Access-token provider exchanging a service-account JWT for an OAuth token.
pub struct GoogleServiceAccountTokenProvider {
    account: GoogleServiceAccount,
    transport: Arc<dyn HttpTransport>,
    cache: Mutex<Option<CachedToken>>,
}

impl GoogleServiceAccountTokenProvider {
    /// Creates a provider for a service account.
    #[must_use]
    pub fn new(account: GoogleServiceAccount, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            account,
            transport,
            cache: Mutex::new(None),
        }
    }

    async fn fetch(&self) -> Result<AccessToken> {
        let assertion = self.account.fresh_jwt_assertion()?;
        let form = jwt_bearer_token_form(&assertion);
        let request = HttpRequest::new(HttpMethod::Post, &self.account.token_uri)
            .header("Accept", "application/json")
            .raw_body(form.into_bytes(), "application/x-www-form-urlencoded");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Google token response is not JSON: {error}"))
        })?;
        if let Some(code) = value.get("error").and_then(serde_json::Value::as_str) {
            let message = value
                .get("error_description")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("Google token error")
                .to_string();
            return Err(Error::Provider {
                code: code.to_string(),
                message,
                status: Some(response.status),
            });
        }
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: text.chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        let token = parse_google_token_response(&value)?;
        let lifetime = if token.expires_in == 0 {
            3600
        } else {
            token.expires_in
        };
        Ok(AccessToken::new(token.access_token, lifetime))
    }
}

#[async_trait]
impl AccessTokenProvider for GoogleServiceAccountTokenProvider {
    async fn access_token(&self) -> Result<AccessToken> {
        let mut guard = self.cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.expires_at > Instant::now() + Duration::from_secs(60) {
                return Ok(AccessToken {
                    value: cached.value.clone(),
                    expires_in: cached
                        .expires_at
                        .saturating_duration_since(Instant::now())
                        .as_secs(),
                    expires_at: Some(cached.expires_at),
                });
            }
        }
        let token = self.fetch().await?;
        *guard = Some(CachedToken {
            value: token.value.clone(),
            expires_at: token.expires_at.unwrap_or_else(Instant::now),
        });
        Ok(token)
    }

    async fn force_refresh(&self) -> Result<AccessToken> {
        let mut guard = self.cache.lock().await;
        let token = self.fetch().await?;
        *guard = Some(CachedToken {
            value: token.value.clone(),
            expires_at: token.expires_at.unwrap_or_else(Instant::now),
        });
        Ok(token)
    }

    async fn invalidate(&self, token: &str) {
        let mut guard = self.cache.lock().await;
        if guard
            .as_ref()
            .is_some_and(|cached| token.is_empty() || cached.value == token)
        {
            *guard = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_jwt_bearer_form_and_parses_google_tokens() {
        let form = jwt_bearer_token_form("header.payload.signature");
        assert!(form.contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer"));
        assert!(form.contains("assertion=header.payload.signature"));
        let parsed = parse_google_token_response(
            &serde_json::json!({"access_token":"token","expires_in":3600}),
        );
        assert!(parsed.is_ok());
        if let Ok(token) = parsed {
            assert_eq!(token.access_token, "token");
            assert_eq!(token.expires_in, 3600);
        }
        assert!(parse_google_token_response(&serde_json::json!({"expires_in":3600})).is_err());
    }
}

//! Sign in with Apple client secret and OAuth token flows.

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::form_urlencoded;

use crate::config::AppleKey;
use crate::jwt::AppleJwtSigner;

const APPLE_AUTH_URL: &str = "https://appleid.apple.com/auth/authorize";
const APPLE_TOKEN_URL: &str = "https://appleid.apple.com/auth/token";
const APPLE_REVOKE_URL: &str = "https://appleid.apple.com/auth/revoke";
const APPLE_AUDIENCE: &str = "https://appleid.apple.com";

/// Sign in with Apple token response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AppleToken {
    /// Access token.
    #[serde(default)]
    pub access_token: String,
    /// Token type.
    #[serde(default)]
    pub token_type: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh token.
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// OIDC id token.
    #[serde(default)]
    pub id_token: Option<String>,
}

/// Sign in with Apple client.
#[derive(Clone)]
pub struct AppleAuthClient {
    key: AppleKey,
    signer: AppleJwtSigner,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for AppleAuthClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppleAuthClient")
            .field("team_id", &self.key.team_id)
            .field("key_id", &self.key.key_id)
            .finish_non_exhaustive()
    }
}

impl AppleAuthClient {
    /// Creates a Sign in with Apple client.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the Apple private key cannot be parsed.
    pub fn new(key: AppleKey, transport: Arc<dyn HttpTransport>) -> Result<Self> {
        let signer = AppleJwtSigner::new(key.key_id.clone(), &key.private_key_pem)?;
        Ok(Self {
            key,
            signer,
            transport,
        })
    }

    /// Builds the ES256 client secret JWT for `client_id`.
    ///
    /// # Errors
    ///
    /// Returns clock, serialization, or signing errors.
    pub fn client_secret(&self, client_id: &str, ttl_seconds: Option<u64>) -> Result<String> {
        let now = current_timestamp()?;
        let ttl = ttl_seconds.unwrap_or(600);
        let claims = serde_json::json!({
            "iss": self.key.team_id,
            "iat": now,
            "exp": now.saturating_add(i64::try_from(ttl).unwrap_or(600)),
            "aud": APPLE_AUDIENCE,
            "sub": client_id,
        });
        self.signer.sign(&claims)
    }

    /// Builds the Sign in with Apple authorization URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when `redirect_uri` or `state` is empty.
    pub fn authorize_url(
        &self,
        client_id: &str,
        redirect_uri: &str,
        state: &str,
        scopes: &[&str],
    ) -> Result<String> {
        if redirect_uri.is_empty() || state.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri and state are required".to_string(),
            ));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("client_id", client_id);
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("response_type", "code");
        query.append_pair("response_mode", "form_post");
        query.append_pair("scope", &scopes.join(" "));
        query.append_pair("state", state);
        Ok(format!("{APPLE_AUTH_URL}?{}", query.finish()))
    }

    async fn post_form(&self, url: &str, form: String) -> Result<Value> {
        let request = HttpRequest::new(HttpMethod::Post, url)
            .header("Accept", "application/json")
            .raw_body(form.into_bytes(), "application/x-www-form-urlencoded");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Apple response is not JSON: {error}"))
        })?;
        if let Some(error) = value.get("error").and_then(Value::as_str) {
            let message = value
                .get("error_description")
                .and_then(Value::as_str)
                .unwrap_or("Apple auth error")
                .to_string();
            return Err(Error::Provider {
                code: error.to_string(),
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
        Ok(value)
    }

    /// Exchanges an authorization code for Apple tokens.
    pub async fn exchange_code(
        &self,
        client_id: &str,
        code: &str,
        redirect_uri: &str,
    ) -> Result<AppleToken> {
        let secret = self.client_secret(client_id, None)?;
        let form = form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", client_id)
            .append_pair("client_secret", &secret)
            .append_pair("code", code)
            .append_pair("grant_type", "authorization_code")
            .append_pair("redirect_uri", redirect_uri)
            .finish();
        let value = self.post_form(APPLE_TOKEN_URL, form).await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Refreshes Apple tokens.
    pub async fn refresh_token(&self, client_id: &str, refresh_token: &str) -> Result<AppleToken> {
        let secret = self.client_secret(client_id, None)?;
        let form = form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", client_id)
            .append_pair("client_secret", &secret)
            .append_pair("refresh_token", refresh_token)
            .append_pair("grant_type", "refresh_token")
            .finish();
        let value = self.post_form(APPLE_TOKEN_URL, form).await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Revokes an Apple token.
    pub async fn revoke_token(&self, client_id: &str, token: &str) -> Result<()> {
        let secret = self.client_secret(client_id, None)?;
        let form = form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", client_id)
            .append_pair("client_secret", &secret)
            .append_pair("token", token)
            .append_pair("token_type_hint", "access_token")
            .finish();
        let _ = self.post_form(APPLE_REVOKE_URL, form).await?;
        Ok(())
    }
}

/// Returns true when the stored secret is a PKCS#8 PEM private key rather than a pre-signed JWT.
#[must_use]
pub fn is_private_key(value: &str) -> bool {
    value.trim().starts_with("-----BEGIN PRIVATE KEY-----")
}

/// Generates an ES256 Apple client secret JWT with an explicit issue time and lifetime.
///
/// # Errors
///
/// Returns input, crypto, or serialization errors.
pub fn generate_client_secret(
    team_id: &str,
    key_id: &str,
    private_key_pem: &str,
    client_id: &str,
    issued_at: u64,
    ttl_seconds: u64,
) -> Result<String> {
    if team_id.trim().is_empty() || key_id.trim().is_empty() || client_id.trim().is_empty() {
        return Err(Error::InvalidInput(
            "Apple team id, key id, and client id are required".to_string(),
        ));
    }
    let signer = AppleJwtSigner::new(key_id.to_string(), private_key_pem)?;
    let exp = issued_at.saturating_add(ttl_seconds);
    let claims = serde_json::json!({
        "iss": team_id,
        "iat": issued_at,
        "exp": exp,
        "aud": APPLE_AUDIENCE,
        "sub": client_id,
    });
    signer.sign(&claims)
}

/// Verifies an Apple ID token for the given client id using Apple JWKS.
pub async fn verify_apple_id_token(
    client_id: &str,
    id_token: &str,
    transport: Arc<dyn HttpTransport>,
) -> Result<crate::identity::AppleIdTokenClaims> {
    crate::identity::AppleIdTokenVerifier::new(client_id, transport)
        .verify(id_token)
        .await
}

fn current_timestamp() -> Result<i64> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| Error::Crypto(error.to_string()))?
        .as_secs();
    i64::try_from(seconds).map_err(|_| Error::Crypto("system time out of range".to_string()))
}

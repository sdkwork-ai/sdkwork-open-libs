//! Google OAuth 2.0 and OIDC user info.

use std::sync::Arc;

use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::form_urlencoded;

/// Google OAuth authorization endpoint.
pub const GOOGLE_AUTHORIZE_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
/// Google accounts origin used for OAuth issuer and redirect validation.
pub const GOOGLE_ACCOUNTS_ORIGIN: &str = "https://accounts.google.com";
/// Google OAuth token endpoint.
pub const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// Google OAuth revoke endpoint.
pub const GOOGLE_REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
/// Google OIDC userinfo endpoint.
pub const GOOGLE_USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";

/// Google OAuth token response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GoogleToken {
    /// Access token.
    #[serde(default)]
    pub access_token: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh token.
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// Granted scopes.
    #[serde(default)]
    pub scope: Option<String>,
    /// Token type (`Bearer`).
    #[serde(default)]
    pub token_type: Option<String>,
    /// OIDC id token.
    #[serde(default)]
    pub id_token: Option<String>,
}

/// Google OIDC user info.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GoogleUserInfo {
    /// Subject id.
    #[serde(default)]
    pub sub: String,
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
    /// Email.
    #[serde(default)]
    pub email: Option<String>,
    /// Whether the email is verified.
    #[serde(default)]
    pub email_verified: Option<bool>,
    /// Locale.
    #[serde(default)]
    pub locale: Option<String>,
}

/// Google OAuth2 client.
#[derive(Clone)]
pub struct GoogleOAuthClient {
    client_id: String,
    client_secret: String,
    transport: Arc<dyn HttpTransport>,
}

impl std::fmt::Debug for GoogleOAuthClient {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GoogleOAuthClient")
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl GoogleOAuthClient {
    /// Creates an OAuth client.
    #[must_use]
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            transport,
        }
    }

    /// Builds the OAuth authorization URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when `redirect_uri` or `state` is empty.
    pub fn authorize_url(
        &self,
        redirect_uri: &str,
        state: &str,
        scopes: &[&str],
        code_challenge: Option<&str>,
    ) -> Result<String> {
        if redirect_uri.is_empty() || state.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri and state are required".to_string(),
            ));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("client_id", &self.client_id);
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("response_type", "code");
        query.append_pair("scope", &scopes.join(" "));
        query.append_pair("state", state);
        query.append_pair("include_granted_scopes", "true");
        if let Some(code_challenge) = code_challenge {
            query.append_pair("code_challenge", code_challenge);
            query.append_pair("code_challenge_method", "S256");
        }
        Ok(format!("{GOOGLE_AUTHORIZE_URL}?{}", query.finish()))
    }

    async fn token_request(&self, form: String) -> Result<GoogleToken> {
        let request = HttpRequest::new(HttpMethod::Post, GOOGLE_TOKEN_URL)
            .header("Accept", "application/json")
            .raw_body(form.into_bytes(), "application/x-www-form-urlencoded");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Google token response is not JSON: {error}"))
        })?;
        if let Some(code) = value.get("error").and_then(Value::as_str) {
            let message = value
                .get("error_description")
                .and_then(Value::as_str)
                .unwrap_or("Google OAuth error")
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
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Exchanges an authorization code for tokens.
    pub async fn exchange_code(
        &self,
        code: &str,
        redirect_uri: &str,
        code_verifier: Option<&str>,
    ) -> Result<GoogleToken> {
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("code", code);
        form.append_pair("client_id", &self.client_id);
        form.append_pair("client_secret", &self.client_secret);
        form.append_pair("redirect_uri", redirect_uri);
        form.append_pair("grant_type", "authorization_code");
        if let Some(code_verifier) = code_verifier {
            form.append_pair("code_verifier", code_verifier);
        }
        self.token_request(form.finish()).await
    }

    /// Refreshes an access token.
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<GoogleToken> {
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("client_id", &self.client_id);
        form.append_pair("client_secret", &self.client_secret);
        form.append_pair("refresh_token", refresh_token);
        form.append_pair("grant_type", "refresh_token");
        self.token_request(form.finish()).await
    }

    /// Revokes a token.
    pub async fn revoke_token(&self, token: &str) -> Result<()> {
        let url = format!("{GOOGLE_REVOKE_URL}?token={}", percent_encode(token));
        let response = self
            .transport
            .send(HttpRequest::new(HttpMethod::Post, url))
            .await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: response.text_lossy().chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        Ok(())
    }

    /// Reads OIDC user info with an access token.
    pub async fn user_info(&self, access_token: &str) -> Result<GoogleUserInfo> {
        let response = self
            .transport
            .send(
                HttpRequest::new(HttpMethod::Get, GOOGLE_USERINFO_URL)
                    .header("Authorization", format!("Bearer {access_token}"))
                    .header("Accept", "application/json"),
            )
            .await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Google userinfo is not JSON: {error}"))
        })?;
        if !(200..300).contains(&response.status) {
            let code = value
                .get("error")
                .and_then(|error| error.get("status").or(Some(error)))
                .and_then(Value::as_str)
                .unwrap_or("HTTP_ERROR")
                .to_string();
            return Err(Error::Provider {
                code,
                message: text.chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        serde_json::from_value(value).map_err(Error::from)
    }
}

impl GoogleOAuthClient {
    /// Verifies an OIDC ID token from this client using Google JWKS.
    pub async fn verify_id_token(
        &self,
        id_token: &str,
    ) -> Result<crate::identity::GoogleIdTokenClaims> {
        crate::identity::GoogleIdTokenVerifier::new(self.client_id.clone(), self.transport.clone())
            .verify(id_token)
            .await
    }
}

fn percent_encode(value: &str) -> String {
    form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

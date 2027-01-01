//! X OAuth 2.0 Authorization Code with PKCE.

use std::fmt;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, PkcePair, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::form_urlencoded;

/// X OAuth2 authorization endpoint.
pub const X_AUTHORIZE_URL: &str = "https://x.com/i/oauth2/authorize";
/// X OAuth2 token endpoint.
pub const X_TOKEN_URL: &str = "https://api.x.com/2/oauth2/token";

/// X OAuth2 token response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct XToken {
    /// Access token.
    #[serde(default)]
    pub access_token: String,
    /// Token type.
    #[serde(default)]
    pub token_type: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh token when offline.access was granted.
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// Granted scopes.
    #[serde(default)]
    pub scope: Option<String>,
}

/// X OAuth2 client.
#[derive(Clone)]
pub struct XOAuth2Client {
    client_id: String,
    client_secret: Option<String>,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for XOAuth2Client {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("XOAuth2Client")
            .field("client_id", &self.client_id)
            .field("has_client_secret", &self.client_secret.is_some())
            .finish_non_exhaustive()
    }
}

impl XOAuth2Client {
    /// Creates an OAuth2 client for a public (PKCE) or confidential client.
    #[must_use]
    pub fn new(
        client_id: impl Into<String>,
        client_secret: Option<impl Into<String>>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: client_secret.map(Into::into),
            transport,
        }
    }

    /// Builds the authorization URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when `redirect_uri` or `state` is empty.
    pub fn authorization_url(
        &self,
        redirect_uri: &str,
        state: &str,
        scopes: &[&str],
        pkce: &PkcePair,
    ) -> Result<String> {
        if redirect_uri.is_empty() || state.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri and state are required".to_string(),
            ));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("response_type", "code");
        query.append_pair("client_id", &self.client_id);
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("scope", &scopes.join(" "));
        query.append_pair("state", state);
        query.append_pair("code_challenge", &pkce.challenge);
        query.append_pair("code_challenge_method", "S256");
        Ok(format!("{X_AUTHORIZE_URL}?{}", query.finish()))
    }

    fn apply_client_auth(&self, form: &mut form_urlencoded::Serializer<'static, String>) {
        if self.client_secret.is_none() {
            form.append_pair("client_id", &self.client_id);
        }
    }

    fn authorization_header(&self) -> Option<String> {
        self.client_secret.as_ref().map(|secret| {
            format!(
                "Basic {}",
                STANDARD.encode(format!("{}:{secret}", self.client_id))
            )
        })
    }

    async fn post_token(&self, form: String) -> Result<XToken> {
        let mut request = HttpRequest::new(HttpMethod::Post, X_TOKEN_URL)
            .header("Accept", "application/json")
            .raw_body(form.into_bytes(), "application/x-www-form-urlencoded");
        if let Some(header) = self.authorization_header() {
            request = request.header("Authorization", header);
        }
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("X token response is not JSON: {error}"))
        })?;
        if let Some(code) = value.get("error").and_then(Value::as_str) {
            let message = value
                .get("error_description")
                .and_then(Value::as_str)
                .unwrap_or("X OAuth error")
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

    /// Exchanges an authorization code using the PKCE verifier.
    pub async fn exchange_code(
        &self,
        code: &str,
        code_verifier: &str,
        redirect_uri: &str,
    ) -> Result<XToken> {
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("grant_type", "authorization_code");
        form.append_pair("code", code);
        form.append_pair("redirect_uri", redirect_uri);
        form.append_pair("code_verifier", code_verifier);
        self.apply_client_auth(&mut form);
        self.post_token(form.finish()).await
    }

    /// Refreshes an access token.
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<XToken> {
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("grant_type", "refresh_token");
        form.append_pair("refresh_token", refresh_token);
        self.apply_client_auth(&mut form);
        self.post_token(form.finish()).await
    }

    /// Revokes an access or refresh token.
    pub async fn revoke_token(&self, token: &str) -> Result<()> {
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("token", token);
        let mut request = HttpRequest::new(HttpMethod::Post, "https://api.x.com/2/oauth2/revoke")
            .raw_body(
                form.finish().into_bytes(),
                "application/x-www-form-urlencoded",
            );
        if let Some(header) = self.authorization_header() {
            request = request.header("Authorization", header);
        }
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: response.text_lossy().chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        Ok(())
    }
}

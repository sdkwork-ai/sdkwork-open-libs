use std::sync::Arc;

use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde::Deserialize;

use crate::{AUTHORIZE_URL, TOKEN_URL, USER_AGENT};

/// Configuration for one GitHub OAuth application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitHubOAuthConfig {
    /// OAuth client id.
    pub client_id: String,
    /// OAuth client secret.
    pub client_secret: String,
    /// OAuth redirect URI registered with GitHub.
    pub redirect_uri: String,
    /// Requested OAuth scopes.
    pub scopes: String,
}

impl GitHubOAuthConfig {
    /// Creates a GitHub OAuth configuration.
    #[must_use]
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        redirect_uri: impl Into<String>,
        scopes: impl Into<String>,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            redirect_uri: redirect_uri.into(),
            scopes: scopes.into(),
        }
    }

    /// Builds the GitHub authorization URL for an OAuth state value.
    #[must_use]
    pub fn build_authorization_url(&self, state: &str) -> String {
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", &self.client_id)
            .append_pair("redirect_uri", &self.redirect_uri)
            .append_pair("scope", &self.scopes)
            .append_pair("state", state)
            .finish();
        format!("{AUTHORIZE_URL}?{query}")
    }
}

/// Result of a GitHub OAuth authorization-code exchange.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthExchangeResult {
    /// GitHub access token.
    pub access_token: String,
    /// Scope granted by GitHub, when reported.
    pub scope: Option<String>,
}

/// GitHub OAuth client.
#[derive(Clone)]
pub struct GitHubOAuthClient {
    config: GitHubOAuthConfig,
    transport: Arc<dyn HttpTransport>,
}

impl GitHubOAuthClient {
    /// Creates a GitHub OAuth client.
    #[must_use]
    pub fn new(config: GitHubOAuthConfig, transport: Arc<dyn HttpTransport>) -> Self {
        Self { config, transport }
    }

    /// Returns the configured OAuth scopes.
    #[must_use]
    pub fn configured_scopes(&self) -> &str {
        self.config.scopes.as_str()
    }

    /// Builds the GitHub authorization URL for an OAuth state value.
    #[must_use]
    pub fn build_authorization_url(&self, state: &str) -> String {
        self.config.build_authorization_url(state)
    }

    /// Exchanges an authorization code for a GitHub access token.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, provider, or response decoding errors.
    pub async fn exchange_code(&self, code: &str) -> Result<OAuthExchangeResult> {
        let body = serde_json::json!({
            "client_id": self.config.client_id,
            "client_secret": self.config.client_secret,
            "code": code,
            "redirect_uri": self.config.redirect_uri,
        });
        let request = HttpRequest::new(HttpMethod::Post, TOKEN_URL)
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/json")
            .json_body(&body)?;
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            let body = response.text_lossy();
            return Err(Error::provider(
                "GITHUB_OAUTH_HTTP",
                format!(
                    "GitHub OAuth token exchange returned {}: {body}",
                    response.status
                ),
                Some(response.status),
            ));
        }
        let payload: OAuthTokenResponse =
            serde_json::from_slice(&response.body).map_err(|error| {
                Error::InvalidResponse(format!(
                    "GitHub OAuth token exchange response is invalid: {error}"
                ))
            })?;
        if let Some(error) = payload.error {
            return Err(Error::provider(
                "GITHUB_OAUTH",
                format!("GitHub OAuth token exchange failed: {error}"),
                Some(response.status),
            ));
        }
        let access_token = payload.access_token.ok_or_else(|| {
            Error::InvalidResponse("GitHub OAuth token exchange returned no access_token".into())
        })?;
        Ok(OAuthExchangeResult {
            access_token,
            scope: payload.scope,
        })
    }
}

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: Option<String>,
    scope: Option<String>,
    error: Option<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;

    #[test]
    fn builds_authorization_url_with_encoded_parameters() {
        let config = GitHubOAuthConfig::new(
            "client id",
            "secret",
            "https://example.test/callback?x=1",
            "read:user,repo",
        );
        let url = config.build_authorization_url("state value");
        assert!(url.starts_with(AUTHORIZE_URL));
        assert!(url.contains("client_id=client+id"));
        assert!(url.contains("scope=read%3Auser%2Crepo"));
        assert!(url.contains("state=state+value"));
    }

    #[tokio::test]
    async fn exchanges_authorization_code_for_token() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "access_token": "gho_token", "scope": "read:user" }))
            .expect("response");
        let config = GitHubOAuthConfig::new(
            "client",
            "secret",
            "https://example.test/callback",
            "read:user,repo",
        );
        let client = GitHubOAuthClient::new(config, transport.clone());
        let result = client.exchange_code("code-1").await.expect("exchange");
        assert_eq!(result.access_token, "gho_token");
        assert_eq!(result.scope.as_deref(), Some("read:user"));
        let request = transport.last_request().expect("request");
        assert_eq!(request.method, HttpMethod::Post);
        assert_eq!(request.url, TOKEN_URL);
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Accept" && value == "application/json")
        );
        let body: serde_json::Value =
            serde_json::from_slice(&request.body.expect("body")).expect("json");
        assert_eq!(body["code"], "code-1");
        assert_eq!(body["client_id"], "client");
    }
}

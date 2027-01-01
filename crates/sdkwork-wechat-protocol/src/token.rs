//! WeChat access-token models and providers.

use async_trait::async_trait;
use serde::Deserialize;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use crate::api::WechatApi;
use crate::error::{Error, Result};
use crate::query::Query;
use crate::transport::WechatTransport;

pub use sdkwork_open_core::token::{
    AccessToken, AccessTokenProvider, DEFAULT_TOKEN_TTL_SECONDS, StaticTokenProvider,
};

/// Strategy used to obtain an enterprise access token with `appid + secret`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenMode {
    /// Use `POST /cgi-bin/stable_token` (recommended, isolated from classic token).
    Stable,
    /// Use `GET /cgi-bin/token` (classic token endpoint).
    Classic,
}

/// Token provider configuration.
#[derive(Clone, Debug)]
pub struct TokenConfig {
    /// Endpoint strategy.
    pub mode: TokenMode,
    /// Refresh this long before expiry.
    pub refresh_lead: Duration,
}

impl Default for TokenConfig {
    fn default() -> Self {
        Self {
            mode: TokenMode::Stable,
            refresh_lead: Duration::from_secs(300),
        }
    }
}

impl TokenConfig {
    /// Uses the stable token endpoint.
    #[must_use]
    pub fn stable() -> Self {
        Self::default()
    }

    /// Uses the classic token endpoint.
    #[must_use]
    pub fn classic() -> Self {
        Self {
            mode: TokenMode::Classic,
            refresh_lead: Duration::from_secs(300),
        }
    }

    /// Overrides the refresh lead.
    #[must_use]
    pub fn with_refresh_lead(mut self, lead: Duration) -> Self {
        self.refresh_lead = lead;
        self
    }
}

#[derive(Clone, Debug)]
struct CachedToken {
    value: String,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct TokenResponse {
    #[serde(default)]
    access_token: String,
    #[serde(default)]
    expires_in: u64,
}

/// Enterprise token provider using `appid + appsecret` with a single-flight cache.
pub struct ClientCredentialTokenProvider {
    app_id: String,
    app_secret: String,
    transport: Arc<dyn WechatTransport>,
    base_url: String,
    config: TokenConfig,
    cache: Mutex<Option<CachedToken>>,
}

impl ClientCredentialTokenProvider {
    /// Creates a provider. The cache is bounded to a single current token.
    #[must_use]
    pub fn new(
        app_id: impl Into<String>,
        app_secret: impl Into<String>,
        transport: Arc<dyn WechatTransport>,
        base_url: impl Into<String>,
        config: TokenConfig,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            app_secret: app_secret.into(),
            transport,
            base_url: base_url.into(),
            config,
            cache: Mutex::new(None),
        }
    }

    async fn fetch(&self, force_refresh: bool) -> Result<AccessToken> {
        let api = WechatApi::new(self.transport.clone(), self.base_url.clone());
        let response: TokenResponse = match self.config.mode {
            TokenMode::Stable => {
                let body = serde_json::json!({
                    "grant_type": "client_credential",
                    "appid": self.app_id,
                    "secret": self.app_secret,
                    "force_refresh": force_refresh,
                });
                api.post_no_token("/cgi-bin/stable_token", Query::new(), &body)
                    .await?
            }
            TokenMode::Classic => {
                let query = Query::new()
                    .push("grant_type", "client_credential")
                    .push("appid", self.app_id.clone())
                    .push("secret", self.app_secret.clone());
                api.get_no_token("/cgi-bin/token", query).await?
            }
        };
        if response.access_token.is_empty() {
            return Err(Error::InvalidResponse(
                "token response did not contain access_token".to_string(),
            ));
        }
        let lifetime = if response.expires_in == 0 {
            DEFAULT_TOKEN_TTL_SECONDS
        } else {
            response.expires_in
        };
        Ok(AccessToken::new(response.access_token, lifetime))
    }
}

#[async_trait]
impl AccessTokenProvider for ClientCredentialTokenProvider {
    async fn access_token(&self) -> Result<AccessToken> {
        // The lock intentionally spans the refresh so concurrent callers share one fetch.
        let mut guard = self.cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.expires_at > Instant::now() + self.config.refresh_lead {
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
        // Releasing only after the fetch keeps token acquisition single-flight.
        let token = self.fetch(false).await?;
        *guard = Some(CachedToken {
            value: token.value.clone(),
            expires_at: token.expires_at.unwrap_or_else(Instant::now),
        });
        Ok(token)
    }

    async fn force_refresh(&self) -> Result<AccessToken> {
        let mut guard = self.cache.lock().await;
        let token = self.fetch(true).await?;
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
    use crate::error::Error;

    struct FailingTransport;

    #[async_trait]
    impl WechatTransport for FailingTransport {
        async fn send(
            &self,
            _request: crate::transport::HttpRequest,
        ) -> Result<crate::transport::HttpResponse> {
            Err(Error::Transport("offline".to_string()))
        }
    }

    #[test]
    fn static_token_never_expires_locally() {
        let token = AccessToken::static_token("demo");
        assert!(!token.is_expired(Duration::from_secs(1)));
    }

    #[test]
    fn new_token_uses_default_ttl_when_zero() {
        let token = AccessToken::new("demo", 0);
        assert_eq!(token.expires_in, DEFAULT_TOKEN_TTL_SECONDS);
    }

    #[tokio::test]
    async fn client_credential_provider_propagates_transport_error() {
        let provider = ClientCredentialTokenProvider::new(
            "wx_demo",
            "secret_demo",
            Arc::new(FailingTransport),
            "https://api.weixin.qq.com",
            TokenConfig::default(),
        );
        let error = provider.access_token().await.err();
        assert!(matches!(error, Some(Error::Transport(_))));
    }
}

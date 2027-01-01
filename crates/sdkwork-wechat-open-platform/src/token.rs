//! Component and authorizer access-token providers for service-provider mode.

use async_trait::async_trait;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use sdkwork_wechat_protocol::token::{AccessToken, AccessTokenProvider, DEFAULT_TOKEN_TTL_SECONDS};
use sdkwork_wechat_protocol::{Error, Query, Result, WechatApi, WechatTransport};

/// Component token exchange path.
pub const COMPONENT_TOKEN_PATH: &str = "/cgi-bin/component/api_component_token";
/// Authorizer token refresh path.
pub const AUTHORIZER_TOKEN_PATH: &str = "/cgi-bin/component/api_authorizer_token";

/// Source of the latest `component_verify_ticket` pushed by WeChat every 10 minutes.
#[async_trait]
pub trait ComponentVerifyTicketProvider: Send + Sync {
    /// Returns the latest non-empty verification ticket.
    async fn verify_ticket(&self) -> Result<String>;
}

/// In-memory, replaceable verification-ticket holder.
#[derive(Debug)]
pub struct MemoryVerifyTicketProvider {
    ticket: std::sync::Mutex<String>,
}

impl MemoryVerifyTicketProvider {
    /// Creates a holder with an initial ticket.
    #[must_use]
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            ticket: std::sync::Mutex::new(initial.into()),
        }
    }

    /// Replaces the stored ticket; call this from the ticket push callback.
    pub fn update(&self, ticket: impl Into<String>) {
        let mut guard = match self.ticket.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *guard = ticket.into();
    }

    /// Returns true when no ticket has been stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self.ticket.lock() {
            Ok(guard) => guard.is_empty(),
            Err(poisoned) => poisoned.into_inner().is_empty(),
        }
    }
}

#[async_trait]
impl ComponentVerifyTicketProvider for MemoryVerifyTicketProvider {
    async fn verify_ticket(&self) -> Result<String> {
        let guard = match self.ticket.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if guard.is_empty() {
            return Err(Error::Token(
                "component_verify_ticket is not available".to_string(),
            ));
        }
        Ok(guard.clone())
    }
}

/// Ticket provider backed by a fixed value.
#[derive(Clone, Debug)]
pub struct StaticVerifyTicketProvider {
    ticket: String,
}

impl StaticVerifyTicketProvider {
    /// Wraps one fixed ticket (useful for tests and single-process deployments).
    #[must_use]
    pub fn new(ticket: impl Into<String>) -> Self {
        Self {
            ticket: ticket.into(),
        }
    }
}

#[async_trait]
impl ComponentVerifyTicketProvider for StaticVerifyTicketProvider {
    async fn verify_ticket(&self) -> Result<String> {
        if self.ticket.is_empty() {
            return Err(Error::Token(
                "component_verify_ticket is not available".to_string(),
            ));
        }
        Ok(self.ticket.clone())
    }
}

/// Alias used by callers that mutate a shared ticket holder.
pub type MutableVerifyTicketProvider = MemoryVerifyTicketProvider;

#[derive(Clone, Debug)]
struct CachedToken {
    value: String,
    expires_at: Instant,
}

#[derive(serde::Deserialize)]
struct ComponentTokenResponse {
    #[serde(default)]
    component_access_token: String,
    #[serde(default)]
    expires_in: u64,
}

/// Provider for `component_access_token`, refreshed from app id, secret, and ticket.
pub struct ComponentTokenProvider {
    component_app_id: String,
    component_app_secret: String,
    ticket_provider: Arc<dyn ComponentVerifyTicketProvider>,
    api: WechatApi,
    refresh_lead: Duration,
    cache: Mutex<Option<CachedToken>>,
}

impl ComponentTokenProvider {
    /// Creates a provider with a single-token cache.
    #[must_use]
    pub fn new(
        component_app_id: impl Into<String>,
        component_app_secret: impl Into<String>,
        ticket_provider: Arc<dyn ComponentVerifyTicketProvider>,
        transport: Arc<dyn WechatTransport>,
        base_url: impl Into<String>,
        refresh_lead: Duration,
    ) -> Self {
        Self {
            component_app_id: component_app_id.into(),
            component_app_secret: component_app_secret.into(),
            ticket_provider,
            api: WechatApi::new(transport, base_url),
            refresh_lead,
            cache: Mutex::new(None),
        }
    }

    async fn fetch(&self) -> Result<AccessToken> {
        let ticket = self.ticket_provider.verify_ticket().await?;
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "component_appsecret": self.component_app_secret,
            "component_verify_ticket": ticket,
        });
        let response: ComponentTokenResponse = self
            .api
            .post_no_token(COMPONENT_TOKEN_PATH, Query::new(), &body)
            .await?;
        if response.component_access_token.is_empty() {
            return Err(Error::InvalidResponse(
                "component token response did not contain component_access_token".to_string(),
            ));
        }
        let lifetime = if response.expires_in == 0 {
            DEFAULT_TOKEN_TTL_SECONDS
        } else {
            response.expires_in
        };
        Ok(AccessToken::new(response.component_access_token, lifetime))
    }
}

#[async_trait]
impl AccessTokenProvider for ComponentTokenProvider {
    async fn access_token(&self) -> Result<AccessToken> {
        let mut guard = self.cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.expires_at > Instant::now() + self.refresh_lead {
                let remaining = cached
                    .expires_at
                    .saturating_duration_since(Instant::now())
                    .as_secs();
                return Ok(AccessToken {
                    value: cached.value.clone(),
                    expires_in: remaining,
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

#[derive(serde::Deserialize)]
struct AuthorizerTokenResponse {
    #[serde(default)]
    authorizer_access_token: String,
    #[serde(default)]
    expires_in: u64,
    #[serde(default)]
    authorizer_refresh_token: String,
}

/// Provider for `authorizer_access_token`, refreshing with the authorizer refresh token.
pub struct AuthorizerTokenProvider {
    component_app_id: String,
    authorizer_app_id: String,
    component_api: WechatApi,
    refresh_token: Mutex<String>,
    refresh_lead: Duration,
    cache: Mutex<Option<CachedToken>>,
}

impl AuthorizerTokenProvider {
    /// Creates a provider for one authorizer application.
    #[must_use]
    pub fn new(
        component_app_id: impl Into<String>,
        authorizer_app_id: impl Into<String>,
        component_api: WechatApi,
        refresh_token: impl Into<String>,
        seed_access_token: Option<AccessToken>,
        refresh_lead: Duration,
    ) -> Self {
        let cached = seed_access_token.map(|token| CachedToken {
            value: token.value,
            expires_at: token.expires_at.unwrap_or_else(Instant::now),
        });
        Self {
            component_app_id: component_app_id.into(),
            authorizer_app_id: authorizer_app_id.into(),
            component_api,
            refresh_token: Mutex::new(refresh_token.into()),
            refresh_lead,
            cache: Mutex::new(cached),
        }
    }

    /// Returns the current authorizer refresh token (it may rotate on refresh).
    pub async fn refresh_token(&self) -> String {
        self.refresh_token.lock().await.clone()
    }

    async fn fetch(&self) -> Result<AccessToken> {
        let refresh_token = self.refresh_token.lock().await.clone();
        if refresh_token.is_empty() {
            return Err(Error::Token(
                "authorizer refresh token is empty; the authorizer must re-authorize".to_string(),
            ));
        }
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "authorizer_appid": self.authorizer_app_id,
            "authorizer_refresh_token": refresh_token,
        });
        let response: AuthorizerTokenResponse = self
            .component_api
            .post(AUTHORIZER_TOKEN_PATH, Query::new(), &body)
            .await?;
        if response.authorizer_access_token.is_empty() {
            return Err(Error::InvalidResponse(
                "authorizer token response did not contain authorizer_access_token".to_string(),
            ));
        }
        if !response.authorizer_refresh_token.is_empty() {
            *self.refresh_token.lock().await = response.authorizer_refresh_token;
        }
        let lifetime = if response.expires_in == 0 {
            DEFAULT_TOKEN_TTL_SECONDS
        } else {
            response.expires_in
        };
        Ok(AccessToken::new(response.authorizer_access_token, lifetime))
    }
}

#[async_trait]
impl AccessTokenProvider for AuthorizerTokenProvider {
    async fn access_token(&self) -> Result<AccessToken> {
        let mut guard = self.cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.expires_at > Instant::now() + self.refresh_lead {
                let remaining = cached
                    .expires_at
                    .saturating_duration_since(Instant::now())
                    .as_secs();
                return Ok(AccessToken {
                    value: cached.value.clone(),
                    expires_in: remaining,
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

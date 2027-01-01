//! Access-token models and provider traits.

use async_trait::async_trait;
use std::time::{Duration, Instant};

use crate::error::Result;

/// Default access-token lifetime assumed when a provider omits `expires_in`.
pub const DEFAULT_TOKEN_TTL_SECONDS: u64 = 7200;

/// An access token returned by a provider.
#[derive(Clone, Debug)]
pub struct AccessToken {
    /// Opaque token value.
    pub value: String,
    /// Provider-declared lifetime in seconds.
    pub expires_in: u64,
    /// Local expiry instant; `None` means the caller manages validity.
    pub expires_at: Option<Instant>,
}

impl AccessToken {
    /// Creates a token with an expiry computed from `expires_in`.
    #[must_use]
    pub fn new(value: impl Into<String>, expires_in: u64) -> Self {
        let lifetime = if expires_in == 0 {
            DEFAULT_TOKEN_TTL_SECONDS
        } else {
            expires_in
        };
        Self {
            value: value.into(),
            expires_in: lifetime,
            expires_at: Some(Instant::now() + Duration::from_secs(lifetime)),
        }
    }

    /// Creates a token whose validity is managed by the caller.
    #[must_use]
    pub fn static_token(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            expires_in: 0,
            expires_at: None,
        }
    }

    /// Returns true when the token is within `lead` of its local expiry.
    #[must_use]
    pub fn is_expired(&self, lead: Duration) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at <= Instant::now() + lead)
    }
}

/// Source of a valid access token for an API executor.
#[async_trait]
pub trait AccessTokenProvider: Send + Sync {
    /// Returns a currently valid token, refreshing it when necessary.
    async fn access_token(&self) -> Result<AccessToken>;

    /// Forces acquisition of a fresh token where the provider supports it.
    async fn force_refresh(&self) -> Result<AccessToken> {
        self.access_token().await
    }

    /// Notifies the provider that the provider rejected `token`; the default is a no-op.
    async fn invalidate(&self, _token: &str) {}
}

/// Provider that returns one caller-managed token and never caches or refreshes.
#[derive(Clone, Debug)]
pub struct StaticTokenProvider {
    token: AccessToken,
}

impl StaticTokenProvider {
    /// Wraps a token value.
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: AccessToken::static_token(token),
        }
    }
}

#[async_trait]
impl AccessTokenProvider for StaticTokenProvider {
    async fn access_token(&self) -> Result<AccessToken> {
        Ok(self.token.clone())
    }
}

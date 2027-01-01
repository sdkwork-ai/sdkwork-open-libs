//! Weibo application credentials and endpoints.

use std::fmt;

/// Weibo API origin.
pub const WEIBO_API_BASE: &str = "https://api.weibo.com";

/// Weibo application credentials.
#[derive(Clone)]
pub struct WeiboCredentials {
    /// App key (`client_id`).
    pub app_key: String,
    /// App secret (`client_secret`).
    pub app_secret: String,
    /// API origin.
    pub base_url: String,
}

impl fmt::Debug for WeiboCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WeiboCredentials")
            .field("app_key", &self.app_key)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl WeiboCredentials {
    /// Creates credentials with the production origin.
    #[must_use]
    pub fn new(app_key: impl Into<String>, app_secret: impl Into<String>) -> Self {
        Self {
            app_key: app_key.into(),
            app_secret: app_secret.into(),
            base_url: WEIBO_API_BASE.to_string(),
        }
    }

    /// Replaces the API origin.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }
}

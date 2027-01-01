//! Runtime configuration for WeChat Open API clients.

use std::time::Duration;

/// Default WeChat API origin.
pub const DEFAULT_API_BASE_URL: &str = "https://api.weixin.qq.com";
/// Default open platform web origin.
pub const DEFAULT_OPEN_BASE_URL: &str = "https://open.weixin.qq.com";
/// Default WeChat Pay API origin.
pub const DEFAULT_PAYMENT_BASE_URL: &str = "https://api.mch.weixin.qq.com";

/// Client configuration shared by all WeChat domain clients.
#[derive(Clone, Debug)]
pub struct WechatConfig {
    /// Origin of the WeChat API, without a trailing slash.
    pub base_url: String,
    /// Per-request timeout for the default reqwest transport.
    pub timeout: Duration,
    /// Refresh an access token this long before WeChat reports it expired.
    pub token_refresh_lead: Duration,
    /// Number of extra attempts after a token-invalid API error.
    pub token_retry_limit: u32,
}

impl Default for WechatConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_API_BASE_URL.to_string(),
            timeout: Duration::from_secs(15),
            token_refresh_lead: Duration::from_secs(300),
            token_retry_limit: 1,
        }
    }
}

impl WechatConfig {
    /// Creates a configuration with the production WeChat origin and defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the API origin.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Replaces the request timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Replaces the token refresh lead.
    #[must_use]
    pub fn with_token_refresh_lead(mut self, lead: Duration) -> Self {
        self.token_refresh_lead = lead;
        self
    }

    /// Replaces the extra token retry count.
    #[must_use]
    pub fn with_token_retry_limit(mut self, limit: u32) -> Self {
        self.token_retry_limit = limit;
        self
    }
}

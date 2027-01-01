//! Mode-independent WeChat application handle shared by all domain clients.

use std::sync::Arc;

use crate::api::WechatApi;
use crate::config::WechatConfig;
use crate::credentials::AppCredentials;
use crate::error::Result;
use crate::token::{
    AccessTokenProvider, ClientCredentialTokenProvider, StaticTokenProvider, TokenConfig,
};
use crate::transport::WechatTransport;

/// One operated WeChat application (mini program or official account).
///
/// Domain clients accept this type directly and do not branch on the access mode. The
/// credentials record whether the application uses enterprise direct access or a service
/// provider; only login/OAuth endpoints that have different wire paths inspect it.
#[derive(Clone, Debug)]
pub struct WechatApp {
    credentials: AppCredentials,
    api: WechatApi,
    base_url: String,
}

impl WechatApp {
    /// Builds a direct-access app from existing credentials, token provider, and transport.
    #[must_use]
    pub fn from_parts(
        credentials: AppCredentials,
        token_provider: Arc<dyn AccessTokenProvider>,
        transport: Arc<dyn WechatTransport>,
        config: WechatConfig,
    ) -> Self {
        let base_url = config.base_url.clone();
        let api = WechatApi::with_config(transport, config, Some(token_provider));
        Self {
            credentials,
            api,
            base_url,
        }
    }

    /// Builds a direct-access app with a static, caller-managed access token.
    #[must_use]
    pub fn with_static_token(
        credentials: AppCredentials,
        token: impl Into<String>,
        transport: Arc<dyn WechatTransport>,
        config: WechatConfig,
    ) -> Self {
        Self::from_parts(
            credentials,
            Arc::new(StaticTokenProvider::new(token)),
            transport,
            config,
        )
    }

    /// Builds a direct-access app and its cached `appid + appsecret` token provider.
    #[must_use]
    pub fn direct_with_config(
        app_id: impl Into<String>,
        app_secret: impl Into<String>,
        transport: Arc<dyn WechatTransport>,
        config: WechatConfig,
    ) -> Self {
        let credentials = AppCredentials::direct(app_id, app_secret);
        let token_config = TokenConfig {
            mode: crate::token::TokenMode::Stable,
            refresh_lead: config.token_refresh_lead,
        };
        let provider = Arc::new(ClientCredentialTokenProvider::new(
            credentials.app_id(),
            credentials.app_secret().unwrap_or_default().to_string(),
            transport.clone(),
            config.base_url.clone(),
            token_config,
        ));
        Self::from_parts(credentials, provider, transport, config)
    }

    /// Builds a direct-access app using the provided transport and default configuration.
    #[must_use]
    pub fn direct_with_transport(
        app_id: impl Into<String>,
        app_secret: impl Into<String>,
        transport: Arc<dyn WechatTransport>,
        base_url: impl Into<String>,
    ) -> Self {
        let config = WechatConfig::default().with_base_url(base_url);
        Self::direct_with_config(app_id, app_secret, transport, config)
    }

    /// Builds a direct-access app with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Transport`] when the HTTP client cannot be constructed.
    #[cfg(feature = "reqwest-transport")]
    pub fn direct(app_id: impl Into<String>, app_secret: impl Into<String>) -> Result<Self> {
        let config = WechatConfig::default();
        let transport: Arc<dyn WechatTransport> =
            Arc::new(crate::transport::ReqwestTransport::new(config.timeout)?);
        Ok(Self::direct_with_config(
            app_id, app_secret, transport, config,
        ))
    }

    /// Builds a service-provider app for an authorizer application.
    ///
    /// `token_provider` supplies the authorizer access token (from the open-platform
    /// crate), while `component_token_provider` supplies the component access token used by
    /// component-specific login and OAuth paths.
    #[must_use]
    pub fn component(
        app_id: impl Into<String>,
        component_app_id: impl Into<String>,
        token_provider: Arc<dyn AccessTokenProvider>,
        component_token_provider: Arc<dyn AccessTokenProvider>,
        transport: Arc<dyn WechatTransport>,
        config: WechatConfig,
    ) -> Self {
        let credentials =
            AppCredentials::component(app_id, component_app_id, component_token_provider);
        Self::from_parts(credentials, token_provider, transport, config)
    }

    /// Returns the credentials and access mode of the operated application.
    #[must_use]
    pub fn credentials(&self) -> &AppCredentials {
        &self.credentials
    }

    /// Returns the operated application id.
    #[must_use]
    pub fn app_id(&self) -> &str {
        self.credentials.app_id()
    }

    /// Returns true for service-provider (component) mode.
    #[must_use]
    pub fn is_component(&self) -> bool {
        self.credentials.is_component()
    }

    /// Returns the shared authenticated API executor.
    #[must_use]
    pub fn api(&self) -> &WechatApi {
        &self.api
    }

    /// Returns the configured API origin.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Consumes the handle and returns the API executor.
    #[must_use]
    pub fn into_api(self) -> WechatApi {
        self.api
    }
}

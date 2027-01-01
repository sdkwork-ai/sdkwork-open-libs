//! Open Platform third-party HTTP client and authorizer session builders.

use std::fmt;
use std::sync::Arc;

use sdkwork_wechat_protocol::token::{AccessToken, AccessTokenProvider};
use sdkwork_wechat_protocol::{
    AppCredentials, Error, Query, Result, StaticTokenProvider, WechatApi, WechatApp, WechatConfig,
    WechatTransport,
};
use url::form_urlencoded;

use crate::models::{
    AuthorizationInfo, AuthorizerInfoResponse, AuthorizerListResponse, AuthorizerOption,
    AuthorizerTokenResponse, PreAuthCode, QueryAuthResponse, SetAuthorizerOptionResponse,
};
use crate::token::{
    AUTHORIZER_TOKEN_PATH, AuthorizerTokenProvider, ComponentTokenProvider,
    ComponentVerifyTicketProvider, StaticVerifyTicketProvider,
};

/// PC authorization entry page.
pub const PC_AUTHORIZATION_PAGE: &str = "https://mp.weixin.qq.com/cgi-bin/componentloginpage";
/// Mobile authorization entry page.
pub const MOBILE_AUTHORIZATION_PAGE: &str = "https://open.weixin.qq.com/wxaopen/safe/bindcomponent";

/// Component verification-ticket push restart path.
pub const START_PUSH_TICKET_PATH: &str = "/cgi-bin/component/api_start_push_ticket";
/// Pre-authorization code creation path.
pub const PRE_AUTH_CODE_PATH: &str = "/cgi-bin/component/api_create_preauthcode";
/// Authorization code exchange path.
pub const QUERY_AUTH_PATH: &str = "/cgi-bin/component/api_query_auth";
/// Authorizer information read path.
pub const AUTHORIZER_INFO_PATH: &str = "/cgi-bin/component/api_get_authorizer_info";
/// Authorizer list read path.
pub const AUTHORIZER_LIST_PATH: &str = "/cgi-bin/component/api_get_authorizer_list";
/// Authorizer option read path.
pub const GET_AUTHORIZER_OPTION_PATH: &str = "/cgi-bin/component/get_authorizer_option";
/// Authorizer option write path.
pub const SET_AUTHORIZER_OPTION_PATH: &str = "/cgi-bin/component/set_authorizer_option";

/// Builds the PC authorization entry URL for a component app.
#[must_use]
pub fn pc_authorization_url(
    component_app_id: &str,
    pre_auth_code: &str,
    redirect_uri: &str,
    auth_type: Option<&str>,
) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    query.append_pair("component_appid", component_app_id);
    query.append_pair("pre_auth_code", pre_auth_code);
    query.append_pair("redirect_uri", redirect_uri);
    if let Some(auth_type) = auth_type {
        query.append_pair("auth_type", auth_type);
    }
    format!("{PC_AUTHORIZATION_PAGE}?{}", query.finish())
}

/// Builds the mobile authorization entry URL for a component app.
#[must_use]
pub fn mobile_authorization_url(
    component_app_id: &str,
    pre_auth_code: &str,
    redirect_uri: &str,
    auth_type: Option<&str>,
) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    query.append_pair("action", "bindcomponent");
    query.append_pair("no_scan", "1");
    query.append_pair("component_appid", component_app_id);
    query.append_pair("pre_auth_code", pre_auth_code);
    query.append_pair("redirect_uri", redirect_uri);
    if let Some(auth_type) = auth_type {
        query.append_pair("auth_type", auth_type);
    }
    format!("{MOBILE_AUTHORIZATION_PAGE}?{}", query.finish())
}

/// Third-party platform client (service-provider mode).
#[derive(Clone)]
pub struct OpenPlatformClient {
    component_app_id: String,
    component_app_secret: String,
    transport: Arc<dyn WechatTransport>,
    config: WechatConfig,
    component_token_provider: Arc<ComponentTokenProvider>,
    explicit_component_token: Option<String>,
}

impl fmt::Debug for OpenPlatformClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenPlatformClient")
            .field("component_app_id", &self.component_app_id)
            .field("base_url", &self.config.base_url)
            .finish_non_exhaustive()
    }
}

impl OpenPlatformClient {
    /// Creates a client from explicit transport and configuration.
    #[must_use]
    pub fn new(
        component_app_id: impl Into<String>,
        component_app_secret: impl Into<String>,
        ticket_provider: Arc<dyn ComponentVerifyTicketProvider>,
        transport: Arc<dyn WechatTransport>,
        config: WechatConfig,
    ) -> Self {
        let component_app_id = component_app_id.into();
        let component_app_secret = component_app_secret.into();
        let provider = Arc::new(ComponentTokenProvider::new(
            component_app_id.clone(),
            component_app_secret.clone(),
            ticket_provider,
            transport.clone(),
            config.base_url.clone(),
            config.token_refresh_lead,
        ));
        Self {
            component_app_id,
            component_app_secret,
            transport,
            config,
            component_token_provider: provider,
            explicit_component_token: None,
        }
    }

    /// Creates a client that always uses the supplied component access token.
    ///
    /// Use this for callers that persist and refresh the component token outside the client.
    #[must_use]
    pub fn with_component_access_token(
        component_app_id: impl Into<String>,
        component_access_token: impl Into<String>,
        transport: Arc<dyn WechatTransport>,
        config: WechatConfig,
    ) -> Self {
        let component_app_id = component_app_id.into();
        let ticket_provider = Arc::new(StaticVerifyTicketProvider::new(""));
        let provider = Arc::new(ComponentTokenProvider::new(
            component_app_id.clone(),
            String::new(),
            ticket_provider,
            transport.clone(),
            config.base_url.clone(),
            config.token_refresh_lead,
        ));
        Self {
            component_app_id,
            component_app_secret: String::new(),
            transport,
            config,
            component_token_provider: provider,
            explicit_component_token: Some(component_access_token.into()),
        }
    }

    /// Creates a client with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Transport`] when the HTTP client cannot be constructed.
    pub fn with_reqwest(
        component_app_id: impl Into<String>,
        component_app_secret: impl Into<String>,
        ticket_provider: Arc<dyn ComponentVerifyTicketProvider>,
    ) -> Result<Self> {
        let config = WechatConfig::default();
        let transport: Arc<dyn WechatTransport> = Arc::new(
            sdkwork_wechat_protocol::transport::ReqwestTransport::new(config.timeout)?,
        );
        Ok(Self::new(
            component_app_id,
            component_app_secret,
            ticket_provider,
            transport,
            config,
        ))
    }

    /// Returns the third-party platform app id.
    #[must_use]
    pub fn component_app_id(&self) -> &str {
        &self.component_app_id
    }

    /// Returns the shared client configuration.
    #[must_use]
    pub fn config(&self) -> &WechatConfig {
        &self.config
    }

    /// Returns the component-token provider as a trait object.
    #[must_use]
    pub fn component_token_provider(&self) -> Arc<dyn AccessTokenProvider> {
        if let Some(token) = &self.explicit_component_token {
            return Arc::new(StaticTokenProvider::new(token.clone()));
        }
        self.component_token_provider.clone()
    }

    /// Returns the concrete component-token provider.
    #[must_use]
    pub fn component_token_provider_handle(&self) -> Arc<ComponentTokenProvider> {
        self.component_token_provider.clone()
    }

    /// Returns an API executor that injects the component access token.
    #[must_use]
    pub fn component_api(&self) -> WechatApi {
        WechatApi::with_config(
            self.transport.clone(),
            self.config.clone(),
            Some(self.component_token_provider()),
        )
    }

    /// Fetches (or reuses) the component access token.
    pub async fn component_access_token(&self) -> Result<AccessToken> {
        if let Some(token) = &self.explicit_component_token {
            return Ok(AccessToken::static_token(token.clone()));
        }
        self.component_token_provider.access_token().await
    }

    /// Calls `api_start_push_ticket` to restart ticket delivery.
    pub async fn start_push_ticket(&self) -> Result<()> {
        let api = WechatApi::new(self.transport.clone(), self.config.base_url.clone());
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "component_secret": self.component_app_secret,
        });
        let _: serde_json::Value = api
            .post_no_token(START_PUSH_TICKET_PATH, Query::new(), &body)
            .await?;
        Ok(())
    }

    /// Creates a pre-authorization code.
    pub async fn create_pre_auth_code(&self) -> Result<PreAuthCode> {
        let body = serde_json::json!({ "component_appid": self.component_app_id });
        self.component_api()
            .post(PRE_AUTH_CODE_PATH, Query::new(), &body)
            .await
    }

    /// Exchanges an authorization code for authorizer tokens and granted scopes.
    pub async fn query_auth(&self, authorization_code: &str) -> Result<QueryAuthResponse> {
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "authorization_code": authorization_code,
        });
        self.component_api()
            .post(QUERY_AUTH_PATH, Query::new(), &body)
            .await
    }

    /// Refreshes one authorizer token from its stored refresh token.
    pub async fn refresh_authorizer_token(
        &self,
        authorizer_app_id: &str,
        authorizer_refresh_token: &str,
    ) -> Result<AuthorizerTokenResponse> {
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "authorizer_appid": authorizer_app_id,
            "authorizer_refresh_token": authorizer_refresh_token,
        });
        self.component_api()
            .post(AUTHORIZER_TOKEN_PATH, Query::new(), &body)
            .await
    }

    /// Builds an authorizer access-token provider from a stored refresh token.
    #[must_use]
    pub fn authorizer_token_provider(
        &self,
        authorizer_app_id: impl Into<String>,
        refresh_token: impl Into<String>,
        seed_access_token: Option<AccessToken>,
    ) -> Arc<AuthorizerTokenProvider> {
        Arc::new(AuthorizerTokenProvider::new(
            self.component_app_id.clone(),
            authorizer_app_id,
            self.component_api(),
            refresh_token,
            seed_access_token,
            self.config.token_refresh_lead,
        ))
    }

    /// Builds an authorizer token provider from a `query_auth` result.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Token`] when the result has no authorizer app id or refresh token,
    /// which means the customer must complete authorization again.
    pub fn authorizer_token_provider_from_auth(
        &self,
        authorization: &AuthorizationInfo,
    ) -> Result<Arc<AuthorizerTokenProvider>> {
        if authorization.authorizer_appid.is_empty() {
            return Err(Error::Token(
                "authorization result has no authorizer_appid".to_string(),
            ));
        }
        if authorization.authorizer_refresh_token.is_empty() {
            return Err(Error::Token(
                "authorization result has no refresh token; re-authorization is required"
                    .to_string(),
            ));
        }
        let seed = if authorization.authorizer_access_token.is_empty() {
            None
        } else {
            Some(AccessToken::new(
                authorization.authorizer_access_token.clone(),
                authorization.expires_in,
            ))
        };
        Ok(self.authorizer_token_provider(
            authorization.authorizer_appid.clone(),
            authorization.authorizer_refresh_token.clone(),
            seed,
        ))
    }

    /// Builds a mode-independent [`WechatApp`] for an authorizer application.
    #[must_use]
    pub fn authorizer_app(
        &self,
        authorizer_app_id: impl Into<String>,
        refresh_token: impl Into<String>,
        seed_access_token: Option<AccessToken>,
    ) -> (WechatApp, Arc<AuthorizerTokenProvider>) {
        let authorizer_app_id = authorizer_app_id.into();
        let provider = self.authorizer_token_provider(
            authorizer_app_id.clone(),
            refresh_token,
            seed_access_token,
        );
        let app = WechatApp::component(
            authorizer_app_id,
            self.component_app_id.clone(),
            provider.clone(),
            self.component_token_provider.clone(),
            self.transport.clone(),
            self.config.clone(),
        );
        (app, provider)
    }

    /// Builds an authorizer [`WechatApp`] from a `query_auth` result.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Token`] when the authorization result is incomplete.
    pub fn authorizer_app_from_auth(
        &self,
        authorization: &AuthorizationInfo,
    ) -> Result<(WechatApp, Arc<AuthorizerTokenProvider>)> {
        let provider = self.authorizer_token_provider_from_auth(authorization)?;
        let app = WechatApp::component(
            authorization.authorizer_appid.clone(),
            self.component_app_id.clone(),
            provider.clone(),
            self.component_token_provider.clone(),
            self.transport.clone(),
            self.config.clone(),
        );
        Ok((app, provider))
    }

    /// Returns credentials for an authorizer without an access-token provider (metadata use).
    #[must_use]
    pub fn authorizer_credentials(&self, authorizer_app_id: impl Into<String>) -> AppCredentials {
        AppCredentials::component(
            authorizer_app_id,
            self.component_app_id.clone(),
            self.component_token_provider.clone(),
        )
    }

    /// Fetches an authorizer account profile and authorization facts.
    pub async fn get_authorizer_info(
        &self,
        authorizer_app_id: &str,
    ) -> Result<AuthorizerInfoResponse> {
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "authorizer_appid": authorizer_app_id,
        });
        self.component_api()
            .post(AUTHORIZER_INFO_PATH, Query::new(), &body)
            .await
    }

    /// Lists authorized accounts.
    pub async fn get_authorizer_list(
        &self,
        offset: u32,
        count: u32,
    ) -> Result<AuthorizerListResponse> {
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "offset": offset,
            "count": count,
        });
        self.component_api()
            .post(AUTHORIZER_LIST_PATH, Query::new(), &body)
            .await
    }

    /// Reads one authorizer option.
    pub async fn get_authorizer_option(
        &self,
        authorizer_app_id: &str,
        option_name: &str,
    ) -> Result<AuthorizerOption> {
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "authorizer_appid": authorizer_app_id,
            "option_name": option_name,
        });
        self.component_api()
            .post(GET_AUTHORIZER_OPTION_PATH, Query::new(), &body)
            .await
    }

    /// Sets one authorizer option.
    pub async fn set_authorizer_option(
        &self,
        authorizer_app_id: &str,
        option_name: &str,
        option_value: &str,
    ) -> Result<SetAuthorizerOptionResponse> {
        let body = serde_json::json!({
            "component_appid": self.component_app_id,
            "authorizer_appid": authorizer_app_id,
            "option_name": option_name,
            "option_value": option_value,
        });
        self.component_api()
            .post(SET_AUTHORIZER_OPTION_PATH, Query::new(), &body)
            .await
    }

    /// Builds the PC authorization entry URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Url`] never for string building; the result is always `Ok` and kept
    /// fallible for API stability.
    pub fn pc_authorization_url(
        &self,
        pre_auth_code: &str,
        redirect_uri: &str,
        auth_type: Option<&str>,
    ) -> Result<String> {
        Ok(pc_authorization_url(
            &self.component_app_id,
            pre_auth_code,
            redirect_uri,
            auth_type,
        ))
    }

    /// Builds the mobile authorization entry URL.
    ///
    /// # Errors
    ///
    /// Kept fallible for API stability; this builder currently cannot fail.
    pub fn mobile_authorization_url(
        &self,
        pre_auth_code: &str,
        redirect_uri: &str,
        auth_type: Option<&str>,
    ) -> Result<String> {
        Ok(mobile_authorization_url(
            &self.component_app_id,
            pre_auth_code,
            redirect_uri,
            auth_type,
        ))
    }
}

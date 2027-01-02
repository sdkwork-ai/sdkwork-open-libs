//! Unified provider-neutral OAuth/OIDC integration definitions and clients.
//!
//! This module is the SDKWork-owned registry of third-party login providers and the single
//! implementation of their authorization-code exchange, identity/userinfo resolution, and
//! OIDC `id_token` verification. Consumers such as `sdkwork-iam` own persistence, policy, and
//! claim mapping but must not hard-code provider endpoints or protocol behavior.

use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde_json::Value;
use url::form_urlencoded;

/// Registry descriptor of one OAuth/OIDC provider.
#[derive(Clone, Copy, Debug)]
pub struct OAuthProviderDescriptor {
    /// Stable provider code (for example `wechat`, `google`, `apple`).
    pub code: &'static str,
    /// Protocol family (`oauth2`, `oidc`, `mini_program`, `sdkwork_oidc`).
    pub protocol_family: &'static str,
    /// Authorization endpoint; empty for mini programs and the self-hosted provider.
    pub authorization_endpoint: &'static str,
    /// Token endpoint; empty only for the self-hosted provider.
    pub token_endpoint: &'static str,
    /// Userinfo endpoint when the provider exposes one.
    pub userinfo_endpoint: Option<&'static str>,
    /// Published OIDC signing-key (JWKS) endpoint when the provider issues `id_token`.
    pub jwks_endpoint: Option<&'static str>,
    /// Default scopes requested by SDKWork integrations.
    pub default_scopes: &'static [&'static str],
    /// Client identifier form parameter (`client_id`, `client_key`, or `appid`).
    pub client_id_parameter: &'static str,
    /// Token request encoding.
    pub token_request_style: OAuthTokenRequestStyle,
    /// Identity/userinfo request style.
    pub userinfo_style: OAuthUserInfoStyle,
    /// Whether the provider supports PKCE S256 with authorization-code flow.
    pub supports_pkce: bool,
}

/// Encoding used for the token endpoint call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OAuthTokenRequestStyle {
    /// `application/x-www-form-urlencoded` POST body.
    Form,
    /// `application/json` POST body.
    Json,
}

/// Request shape used to resolve the authenticated identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OAuthUserInfoStyle {
    /// Bearer authorization header.
    Bearer,
    /// WeChat query parameters `access_token`, `openid`, `lang`.
    WechatQuery,
    /// Weibo query parameters `access_token`, `uid`.
    WeiboQuery,
    /// Baidu query parameter `access_token`.
    BaiduQuery,
    /// Douyin JSON body `access_token`, `open_id`.
    DouyinJson,
    /// Huawei form body `access_token`.
    HuaweiForm,
    /// QQ openid resolution plus `oauth_consumer_key`/`openid` userinfo call.
    Qq,
    /// Alipay signed `alipay.user.info.share` gateway call.
    Alipay,
    /// No userinfo endpoint (identity comes from the token or `id_token`).
    None,
}

const OIDC_SCOPES: &[&str] = &["openid", "email", "profile"];

/// Apple's OIDC issuer identifier.
pub const APPLE_ISSUER: &str = "https://appleid.apple.com";

macro_rules! provider {
    ($code:expr, $family:expr, $auth:expr, $token:expr, $userinfo:expr, $jwks:expr, $scopes:expr, $id_param:expr, $token_style:expr, $userinfo_style:expr, $pkce:expr) => {
        OAuthProviderDescriptor {
            code: $code,
            protocol_family: $family,
            authorization_endpoint: $auth,
            token_endpoint: $token,
            userinfo_endpoint: $userinfo,
            jwks_endpoint: $jwks,
            default_scopes: $scopes,
            client_id_parameter: $id_param,
            token_request_style: $token_style,
            userinfo_style: $userinfo_style,
            supports_pkce: $pkce,
        }
    };
}

const NULL_JWKS: Option<&str> = None;

const PROVIDERS: &[OAuthProviderDescriptor] = &[
    provider!(
        "sdkwork",
        "sdkwork_oidc",
        "",
        "",
        None,
        NULL_JWKS,
        OIDC_SCOPES,
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "wechat",
        "oauth2",
        "https://open.weixin.qq.com/connect/oauth2/authorize",
        "https://api.weixin.qq.com/sns/oauth2/access_token",
        Some("https://api.weixin.qq.com/sns/userinfo"),
        NULL_JWKS,
        &["snsapi_userinfo"],
        "appid",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::WechatQuery,
        false
    ),
    provider!(
        "wechat_mini_program",
        "mini_program",
        "",
        "https://api.weixin.qq.com/sns/jscode2session",
        None,
        NULL_JWKS,
        &[],
        "appid",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::None,
        false
    ),
    provider!(
        "wechat_open",
        "oauth2",
        "https://open.weixin.qq.com/connect/qrconnect",
        "https://api.weixin.qq.com/sns/oauth2/access_token",
        Some("https://api.weixin.qq.com/sns/userinfo"),
        NULL_JWKS,
        &["snsapi_login"],
        "appid",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::WechatQuery,
        false
    ),
    provider!(
        "alipay",
        "oauth2",
        "https://openauth.alipay.com/oauth2/publicAppAuthorize.htm",
        "https://openapi.alipay.com/gateway.do",
        None,
        NULL_JWKS,
        &["auth_user"],
        "app_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Alipay,
        false
    ),
    provider!(
        "douyin",
        "oauth2",
        "https://open.douyin.com/platform/oauth/connect/",
        "https://open.douyin.com/oauth/access_token/",
        Some("https://open.douyin.com/oauth/userinfo/"),
        NULL_JWKS,
        &["user_info"],
        "client_key",
        OAuthTokenRequestStyle::Json,
        OAuthUserInfoStyle::DouyinJson,
        false
    ),
    provider!(
        "qq",
        "oauth2",
        "https://graph.qq.com/oauth2.0/authorize",
        "https://graph.qq.com/oauth2.0/token",
        Some("https://graph.qq.com/user/get_user_info"),
        NULL_JWKS,
        &["get_user_info"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Qq,
        false
    ),
    provider!(
        "weibo",
        "oauth2",
        "https://api.weibo.com/oauth2/authorize",
        "https://api.weibo.com/oauth2/access_token",
        Some("https://api.weibo.com/2/users/show.json"),
        NULL_JWKS,
        &["email"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::WeiboQuery,
        false
    ),
    provider!(
        "baidu",
        "oauth2",
        "https://openapi.baidu.com/oauth/2.0/authorize",
        "https://openapi.baidu.com/oauth/2.0/token",
        Some("https://openapi.baidu.com/rest/2.0/passport/users/getInfo"),
        NULL_JWKS,
        &["basic"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::BaiduQuery,
        false
    ),
    provider!(
        "huawei",
        "oauth2",
        "https://oauth-login.cloud.huawei.com/oauth2/v3/authorize",
        "https://oauth-login.cloud.huawei.com/oauth2/v3/token",
        Some("https://account.cloud.huawei.com/rest.php?nsp_svc=GOpen.User.getInfo"),
        NULL_JWKS,
        &["openid", "profile"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::HuaweiForm,
        false
    ),
    provider!(
        "google",
        "oidc",
        "https://accounts.google.com/o/oauth2/v2/auth",
        "https://oauth2.googleapis.com/token",
        Some("https://openidconnect.googleapis.com/v1/userinfo"),
        Some("https://www.googleapis.com/oauth2/v3/certs"),
        OIDC_SCOPES,
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "github",
        "oauth2",
        "https://github.com/login/oauth/authorize",
        "https://github.com/login/oauth/access_token",
        Some("https://api.github.com/user"),
        NULL_JWKS,
        &["read:user", "user:email"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        false
    ),
    provider!(
        "twitter",
        "oauth2",
        "https://twitter.com/i/oauth2/authorize",
        "https://api.twitter.com/2/oauth2/token",
        Some("https://api.twitter.com/2/users/me?user.fields=profile_image_url"),
        NULL_JWKS,
        &["tweet.read", "users.read", "offline.access"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "facebook",
        "oauth2",
        "https://www.facebook.com/dialog/oauth",
        "https://graph.facebook.com/oauth/access_token",
        Some("https://graph.facebook.com/me?fields=id,name,email,picture"),
        NULL_JWKS,
        &["email", "public_profile"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        false
    ),
    provider!(
        "microsoft",
        "oidc",
        "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
        "https://login.microsoftonline.com/common/oauth2/v2.0/token",
        Some("https://graph.microsoft.com/oidc/userinfo"),
        Some("https://login.microsoftonline.com/common/discovery/v2.0/keys"),
        OIDC_SCOPES,
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "apple",
        "oidc",
        "https://appleid.apple.com/auth/authorize",
        "https://appleid.apple.com/auth/token",
        None,
        Some("https://appleid.apple.com/auth/keys"),
        &[],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::None,
        true
    ),
    provider!(
        "linkedin",
        "oauth2",
        "https://www.linkedin.com/oauth/v2/authorization",
        "https://www.linkedin.com/oauth/v2/accessToken",
        Some("https://api.linkedin.com/v2/userinfo"),
        NULL_JWKS,
        &["openid", "profile", "email"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        false
    ),
    provider!(
        "line",
        "oauth2",
        "https://access.line.me/oauth2/v2.1/authorize",
        "https://api.line.me/oauth2/v2.1/token",
        Some("https://api.line.me/v2/profile"),
        NULL_JWKS,
        &["profile", "openid", "email"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "tiktok",
        "oauth2",
        "https://www.tiktok.com/v2/auth/authorize/",
        "https://open.tiktokapis.com/v2/oauth/token/",
        Some("https://open.tiktokapis.com/v2/user/info/"),
        NULL_JWKS,
        &["user.info.basic"],
        "client_key",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "amazon",
        "oauth2",
        "https://www.amazon.com/ap/oa",
        "https://api.amazon.com/auth/o2/token",
        Some("https://api.amazon.com/user/profile"),
        NULL_JWKS,
        &["profile"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        false
    ),
    provider!(
        "discord",
        "oauth2",
        "https://discord.com/api/oauth2/authorize",
        "https://discord.com/api/oauth2/token",
        Some("https://discord.com/api/users/@me"),
        NULL_JWKS,
        &["identify", "email"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "slack",
        "oauth2",
        "https://slack.com/openid/connect/authorize",
        "https://slack.com/api/oauth.v2.access",
        Some("https://slack.com/api/openid.connect.userInfo"),
        NULL_JWKS,
        &["openid", "profile", "email"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        true
    ),
    provider!(
        "yahoo",
        "oauth2",
        "https://api.login.yahoo.com/oauth2/request_auth",
        "https://api.login.yahoo.com/oauth2/get_token",
        Some("https://api.login.yahoo.com/openid/v1/userinfo"),
        NULL_JWKS,
        OIDC_SCOPES,
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        false
    ),
    provider!(
        "reddit",
        "oauth2",
        "https://www.reddit.com/api/v1/authorize",
        "https://www.reddit.com/api/v1/access_token",
        Some("https://oauth.reddit.com/api/v1/me"),
        NULL_JWKS,
        &["identity"],
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        false
    ),
    provider!(
        "paypal",
        "oauth2",
        "https://www.paypal.com/signin/authorize",
        "https://api-m.paypal.com/v1/oauth2/token",
        Some("https://api-m.paypal.com/v1/identity/oauth2/userinfo"),
        NULL_JWKS,
        OIDC_SCOPES,
        "client_id",
        OAuthTokenRequestStyle::Form,
        OAuthUserInfoStyle::Bearer,
        false
    ),
];

/// Returns all built-in provider descriptors.
#[must_use]
pub fn builtin_providers() -> &'static [OAuthProviderDescriptor] {
    PROVIDERS
}

/// Returns one built-in provider descriptor by normalized provider code.
#[must_use]
pub fn builtin_provider(provider_code: &str) -> Option<&'static OAuthProviderDescriptor> {
    let code = provider_code.trim().to_ascii_lowercase();
    PROVIDERS.iter().find(|provider| provider.code == code)
}

/// Built-in authorization endpoint for a provider code.
#[must_use]
pub fn builtin_authorization_endpoint(provider_code: &str) -> Option<&'static str> {
    builtin_provider(provider_code)
        .map(|provider| provider.authorization_endpoint)
        .filter(|endpoint| !endpoint.is_empty())
}

/// Built-in token endpoint for a provider code.
#[must_use]
pub fn builtin_token_endpoint(provider_code: &str) -> Option<&'static str> {
    builtin_provider(provider_code)
        .map(|provider| provider.token_endpoint)
        .filter(|endpoint| !endpoint.is_empty())
}

/// Built-in userinfo endpoint for a provider code.
#[must_use]
pub fn builtin_userinfo_endpoint(provider_code: &str) -> Option<&'static str> {
    builtin_provider(provider_code).and_then(|provider| provider.userinfo_endpoint)
}

/// Built-in default scopes for a provider code.
#[must_use]
pub fn builtin_default_scopes(provider_code: &str) -> Vec<String> {
    builtin_provider(provider_code)
        .map(|provider| {
            provider
                .default_scopes
                .iter()
                .map(|scope| (*scope).to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Provider-neutral OAuth client configuration for one integration connection.
#[derive(Clone)]
pub struct OAuthClientConfig {
    /// Normalized provider code.
    pub provider_code: String,
    /// Provider-side OAuth client id / app id / app key.
    pub client_id: String,
    /// Provider-side OAuth client secret or application private key.
    pub client_secret: String,
    /// Provider application reference (for example Apple `teamId:keyId`).
    pub provider_app_id: Option<String>,
    /// Provider tenant reference (alternate carrier for Apple `teamId:keyId`).
    pub provider_tenant_id: Option<String>,
    /// Client authentication method (`client_secret_post`, `client_secret_basic`, `none`).
    pub client_auth_method: String,
    /// Resolved token endpoint (built-in default or tenant override).
    pub token_endpoint: String,
    /// Resolved userinfo endpoint (built-in default or tenant override).
    pub userinfo_endpoint: Option<String>,
    /// Whether the provider exposes a userinfo endpoint.
    pub supports_userinfo: bool,
}

impl fmt::Debug for OAuthClientConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OAuthClientConfig")
            .field("provider_code", &self.provider_code)
            .field("client_id", &self.client_id)
            .field("client_auth_method", &self.client_auth_method)
            .field("has_client_secret", &!self.client_secret.is_empty())
            .field("has_token_endpoint", &!self.token_endpoint.is_empty())
            .finish_non_exhaustive()
    }
}

impl OAuthClientConfig {
    /// Creates a configuration with the built-in provider endpoints and scopes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] for an unknown provider or missing built-in token endpoint.
    pub fn new(provider_code: &str, client_id: &str, client_secret: &str) -> Result<Self> {
        let normalized = provider_code.trim().to_ascii_lowercase();
        let descriptor = builtin_provider(&normalized)
            .ok_or_else(|| Error::Config(format!("unknown OAuth provider: {normalized}")))?;
        Ok(Self {
            provider_code: normalized,
            client_id: client_id.to_string(),
            client_secret: client_secret.to_string(),
            provider_app_id: None,
            provider_tenant_id: None,
            client_auth_method: "client_secret_post".to_string(),
            token_endpoint: descriptor.token_endpoint.to_string(),
            userinfo_endpoint: descriptor.userinfo_endpoint.map(str::to_string),
            supports_userinfo: descriptor.userinfo_endpoint.is_some(),
        })
    }

    /// Replaces the token endpoint with an operator override.
    #[must_use]
    pub fn with_token_endpoint(mut self, endpoint: &str) -> Self {
        self.token_endpoint = endpoint.to_string();
        self
    }

    /// Replaces the userinfo endpoint with an operator override.
    #[must_use]
    pub fn with_userinfo_endpoint(mut self, endpoint: Option<&str>) -> Self {
        self.userinfo_endpoint = endpoint.map(str::to_string);
        self
    }

    /// Sets the client authentication method.
    #[must_use]
    pub fn with_client_auth_method(mut self, method: &str) -> Self {
        self.client_auth_method = method.to_string();
        self
    }

    /// Sets the provider application reference.
    #[must_use]
    pub fn with_provider_app_id(mut self, value: Option<&str>) -> Self {
        self.provider_app_id = value.map(str::to_string);
        self
    }

    /// Sets the provider tenant reference.
    #[must_use]
    pub fn with_provider_tenant_id(mut self, value: Option<&str>) -> Self {
        self.provider_tenant_id = value.map(str::to_string);
        self
    }

    /// Sets whether the provider exposes userinfo.
    #[must_use]
    pub fn with_supports_userinfo(mut self, value: bool) -> Self {
        self.supports_userinfo = value;
        self
    }

    /// Returns the provider descriptor for this configuration.
    #[must_use]
    pub fn descriptor(&self) -> Option<&'static OAuthProviderDescriptor> {
        builtin_provider(&self.provider_code)
    }
}

/// Normalized OAuth token result.
#[derive(Clone, Debug, Default)]
pub struct OAuthToken {
    /// Access token.
    pub access_token: String,
    /// Token type reported by the provider.
    pub token_type: Option<String>,
    /// Access-token lifetime in seconds.
    pub expires_in: Option<u64>,
    /// Refresh token when issued.
    pub refresh_token: Option<String>,
    /// Scope granted by the provider.
    pub granted_scope: Option<String>,
    /// Provider open id (WeChat, Douyin, TikTok, Apple).
    pub open_id: Option<String>,
    /// Provider union id when issued.
    pub union_id: Option<String>,
    /// Provider user/account id (Weibo uid, Alipay user id).
    pub uid: Option<String>,
    /// OIDC `id_token` when issued.
    pub id_token: Option<String>,
}

fn default_transport() -> Result<Arc<dyn HttpTransport>> {
    let transport = sdkwork_open_core::transport::ReqwestTransport::new(Duration::from_secs(20))?;
    Ok(Arc::new(transport))
}

fn summarize(body: &str) -> String {
    body.chars().take(300).collect()
}

/// Splits an Apple signing-key reference (`teamId:keyId`).
///
/// # Errors
///
/// Returns [`Error::Config`] when the reference is missing or malformed.
pub fn parse_apple_key_reference(value: Option<&str>) -> Result<(&str, &str)> {
    let reference = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| Error::Config("Apple connection requires `teamId:keyId`".to_string()))?;
    let (team_id, key_id) = reference
        .split_once(':')
        .ok_or_else(|| Error::Config("Apple key reference must be `teamId:keyId`".to_string()))?;
    let team_id = team_id.trim();
    let key_id = key_id.trim();
    if team_id.is_empty() || key_id.is_empty() {
        return Err(Error::Config(
            "Apple key reference must be `teamId:keyId`".to_string(),
        ));
    }
    Ok((team_id, key_id))
}

fn is_private_key(secret: &str) -> bool {
    secret.trim().starts_with("-----BEGIN PRIVATE KEY-----")
}

/// Exchanges an authorization code for a normalized OAuth token.
///
/// # Errors
///
/// Returns configuration, transport, provider, or response errors.
pub async fn exchange_authorization_code(
    config: &OAuthClientConfig,
    code: &str,
    redirect_uri: &str,
    pkce_verifier: Option<&str>,
) -> Result<OAuthToken> {
    let transport = default_transport()?;
    exchange_authorization_code_with_transport(config, code, redirect_uri, pkce_verifier, transport)
        .await
}

/// Exchanges an authorization code using an injected transport (for tests).
///
/// # Errors
///
/// Returns configuration, transport, provider, or response errors.
pub async fn exchange_authorization_code_with_transport(
    config: &OAuthClientConfig,
    code: &str,
    redirect_uri: &str,
    pkce_verifier: Option<&str>,
    transport: Arc<dyn HttpTransport>,
) -> Result<OAuthToken> {
    let provider = &config.provider_code;
    match provider.as_str() {
        "alipay" => exchange_alipay_code(config, code, transport).await,
        "apple" if is_private_key(&config.client_secret) => {
            exchange_apple_code(config, code, redirect_uri, transport).await
        }
        "wechat" | "wechat_open" | "wechat_mini_program" => {
            exchange_wechat_code(config, code, transport).await
        }
        _ => exchange_generic_code(config, code, redirect_uri, pkce_verifier, transport).await,
    }
}

async fn exchange_alipay_code(
    config: &OAuthClientConfig,
    code: &str,
    transport: Arc<dyn HttpTransport>,
) -> Result<OAuthToken> {
    let credentials = sdkwork_open_alipay::AlipayCredentials::new(
        config.client_id.clone(),
        config.client_secret.clone(),
    )
    .with_gateway(config.token_endpoint.clone());
    let client = sdkwork_open_alipay::AlipayClient::new(credentials, transport)?;
    let token = client.exchange_oauth_code(code).await?;
    Ok(OAuthToken {
        access_token: token.access_token,
        token_type: Some("bearer".to_string()),
        expires_in: Some(token.expires_in),
        refresh_token: Some(token.refresh_token).filter(|value| !value.is_empty()),
        granted_scope: None,
        open_id: None,
        union_id: None,
        uid: Some(token.user_id).filter(|value| !value.is_empty()),
        id_token: None,
    })
}

async fn exchange_apple_code(
    config: &OAuthClientConfig,
    code: &str,
    redirect_uri: &str,
    transport: Arc<dyn HttpTransport>,
) -> Result<OAuthToken> {
    let (team_id, key_id) = parse_apple_key_reference(
        config
            .provider_app_id
            .as_deref()
            .or(config.provider_tenant_id.as_deref()),
    )?;
    let key = sdkwork_open_apple::AppleKey::new(team_id, key_id, config.client_secret.clone());
    let client = sdkwork_open_apple::AppleAuthClient::new(key, transport)?;
    let token = client
        .exchange_code(&config.client_id, code, redirect_uri)
        .await?;
    Ok(OAuthToken {
        access_token: token.access_token,
        token_type: Some(token.token_type),
        expires_in: Some(token.expires_in),
        refresh_token: token.refresh_token,
        granted_scope: None,
        open_id: None,
        union_id: None,
        uid: None,
        id_token: token.id_token,
    })
}

async fn exchange_wechat_code(
    config: &OAuthClientConfig,
    code: &str,
    transport: Arc<dyn HttpTransport>,
) -> Result<OAuthToken> {
    // Scope the serializer so its non-Sync encoding override is dropped
    // before the first await; otherwise this future is not `Send` and cannot
    // be used from an axum handler.
    let query = {
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("appid", &config.client_id);
        query.append_pair("secret", &config.client_secret);
        if config.provider_code == "wechat_mini_program" {
            query.append_pair("js_code", code);
        } else {
            query.append_pair("code", code);
        }
        query.append_pair("grant_type", "authorization_code");
        query.finish().to_owned()
    };
    let url = format!("{}?{}", config.token_endpoint, query);
    let request = HttpRequest::new(HttpMethod::Get, url).header("Accept", "application/json");
    let response = transport.send(request).await?;
    let body = response.text_lossy();
    if !(200..300).contains(&response.status) {
        return Err(Error::provider(
            "WECHAT_OAUTH_HTTP_ERROR",
            format!(
                "WeChat OAuth token exchange failed with status {}: {}",
                response.status,
                summarize(&body)
            ),
            Some(response.status),
        ));
    }
    parse_oauth_token_response(&body, &config.provider_code)
}

fn client_id_parameter(config: &OAuthClientConfig) -> String {
    config
        .descriptor()
        .map(|descriptor| descriptor.client_id_parameter.to_string())
        .unwrap_or_else(|| "client_id".to_string())
}

async fn exchange_generic_code(
    config: &OAuthClientConfig,
    code: &str,
    redirect_uri: &str,
    pkce_verifier: Option<&str>,
    transport: Arc<dyn HttpTransport>,
) -> Result<OAuthToken> {
    let auth_method = config.client_auth_method.trim().to_ascii_lowercase();
    let provider = &config.provider_code;
    let client_id_param = client_id_parameter(config);
    let mut request = HttpRequest::new(HttpMethod::Post, config.token_endpoint.clone())
        .header("Accept", "application/json");

    let effective_secret = config.client_secret.clone();

    if provider == "douyin" {
        let body = serde_json::json!({
            "client_key": config.client_id,
            "client_secret": effective_secret,
            "code": code,
            "grant_type": "authorization_code",
        });
        request = request.json_body(&body)?;
    } else {
        if auth_method == "client_secret_basic" {
            let credentials = base64::engine::general_purpose::STANDARD
                .encode(format!("{}:{}", config.client_id, effective_secret));
            request = request.header("Authorization", format!("Basic {credentials}"));
        }
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("grant_type", "authorization_code");
        form.append_pair("code", code);
        form.append_pair("redirect_uri", redirect_uri);
        form.append_pair(&client_id_param, &config.client_id);
        if auth_method != "client_secret_basic" && auth_method != "none" {
            form.append_pair("client_secret", &effective_secret);
        }
        if let Some(verifier) = pkce_verifier
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            form.append_pair("code_verifier", verifier);
        }
        request = request
            .header("Content-Type", "application/x-www-form-urlencoded")
            .raw_body(
                form.finish().into_bytes(),
                "application/x-www-form-urlencoded",
            );
    }

    let response = transport.send(request).await?;
    let body = response.text_lossy();
    if !(200..300).contains(&response.status) {
        return Err(Error::provider(
            "OAUTH_HTTP_ERROR",
            format!(
                "oauth token exchange failed with status {}: {}",
                response.status,
                summarize(&body)
            ),
            Some(response.status),
        ));
    }
    parse_oauth_token_response(&body, provider)
}

/// Parses a provider token response (JSON, URL-encoded, or nested `data`) into a normalized token.
///
/// # Errors
///
/// Returns [`Error::InvalidResponse`] or [`Error::Provider`] for malformed/error responses.
pub fn parse_oauth_token_response(body: &str, provider_code: &str) -> Result<OAuthToken> {
    if let Ok(value) = serde_json::from_str::<Value>(body) {
        return extract_token_response(&value);
    }
    if provider_code == "github" || body.contains("access_token=") {
        let mut token = OAuthToken::default();
        for segment in body.split('&') {
            let Some((key, raw_value)) = segment.split_once('=') else {
                continue;
            };
            let value = raw_value.trim().to_string();
            match key {
                "access_token" => token.access_token = value,
                "scope" => token.granted_scope = Some(value),
                "refresh_token" => token.refresh_token = Some(value),
                "openid" => token.open_id = Some(value),
                "uid" => token.uid = Some(value),
                _ => {}
            }
        }
        if !token.access_token.is_empty() {
            token.token_type = Some("bearer".to_string());
            return Ok(token);
        }
    }
    Err(Error::InvalidResponse(format!(
        "parse oauth token response failed: {}",
        summarize(body)
    )))
}

fn string_field(value: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        match value.get(*key) {
            Some(Value::String(text)) if !text.trim().is_empty() => return Some(text.clone()),
            Some(Value::Number(number)) => return Some(number.to_string()),
            _ => {}
        }
    }
    None
}

fn extract_token_response(value: &Value) -> Result<OAuthToken> {
    if let Some(error_code) = value.get("errcode").and_then(Value::as_i64) {
        if error_code != 0 {
            let message = value
                .get("errmsg")
                .and_then(Value::as_str)
                .unwrap_or("provider error");
            return Err(Error::api(error_code, message));
        }
    }
    if value.get("access_token").is_none() {
        if let Some(data) = value.get("data") {
            return extract_token_response(data);
        }
        if let Some(error) = value.get("error") {
            let code = error
                .as_str()
                .or_else(|| error.get("code").and_then(Value::as_str))
                .unwrap_or("OAUTH_ERROR")
                .to_string();
            let message = value
                .get("error_description")
                .or_else(|| value.get("message"))
                .and_then(Value::as_str)
                .unwrap_or("oauth provider error")
                .to_string();
            return Err(Error::provider(code, message, None));
        }
    }
    let access_token = value
        .get("access_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or_else(|| {
            Error::InvalidResponse("oauth token response is missing access_token".to_string())
        })?
        .to_string();
    let expires_in = value.get("expires_in").and_then(|item| {
        item.as_u64()
            .or_else(|| item.as_str().and_then(|text| text.parse::<u64>().ok()))
    });
    Ok(OAuthToken {
        access_token,
        token_type: string_field(value, &["token_type"]),
        expires_in,
        refresh_token: string_field(value, &["refresh_token"]),
        granted_scope: string_field(value, &["scope"]),
        open_id: string_field(value, &["openid", "open_id"]),
        union_id: string_field(value, &["unionid", "union_id"]),
        uid: string_field(value, &["uid"]),
        id_token: string_field(value, &["id_token"]),
    })
}

/// Resolves normalized identity/userinfo claims for an OAuth token.
///
/// # Errors
///
/// Returns configuration, transport, provider, or response errors.
pub async fn identity_claims(config: &OAuthClientConfig, token: &OAuthToken) -> Result<Value> {
    let transport = default_transport()?;
    identity_claims_with_transport(config, token, transport).await
}

/// Resolves identity/userinfo claims using an injected transport (for tests).
///
/// # Errors
///
/// Returns configuration, transport, provider, or response errors.
pub async fn identity_claims_with_transport(
    config: &OAuthClientConfig,
    token: &OAuthToken,
    transport: Arc<dyn HttpTransport>,
) -> Result<Value> {
    match config.provider_code.as_str() {
        "alipay" => alipay_identity_claims(config, token, transport).await,
        "qq" => qq_identity_claims(config, token, transport).await,
        _ => generic_identity_claims(config, token, transport).await,
    }
}

async fn alipay_identity_claims(
    config: &OAuthClientConfig,
    token: &OAuthToken,
    transport: Arc<dyn HttpTransport>,
) -> Result<Value> {
    let credentials = sdkwork_open_alipay::AlipayCredentials::new(
        config.client_id.clone(),
        config.client_secret.clone(),
    )
    .with_gateway(config.token_endpoint.clone());
    let client = sdkwork_open_alipay::AlipayClient::new(credentials, transport)?;
    let user = client.user_info(&token.access_token).await?;
    serde_json::to_value(user).map_err(Error::from)
}

async fn generic_identity_claims(
    config: &OAuthClientConfig,
    token: &OAuthToken,
    transport: Arc<dyn HttpTransport>,
) -> Result<Value> {
    let Some(endpoint) = config
        .userinfo_endpoint
        .as_deref()
        .filter(|value| !value.is_empty())
    else {
        return Err(Error::Config(format!(
            "OAuth provider {} has no userinfo endpoint",
            config.provider_code
        )));
    };
    let style = config
        .descriptor()
        .map(|descriptor| descriptor.userinfo_style)
        .unwrap_or(OAuthUserInfoStyle::Bearer);
    let request = match style {
        OAuthUserInfoStyle::DouyinJson => {
            let body = serde_json::json!({
                "access_token": token.access_token,
                "open_id": token.open_id.clone().unwrap_or_default(),
            });
            HttpRequest::new(HttpMethod::Post, endpoint)
                .header("Accept", "application/json")
                .json_body(&body)?
        }
        OAuthUserInfoStyle::HuaweiForm => {
            let form = form_urlencoded::Serializer::new(String::new())
                .append_pair("access_token", &token.access_token)
                .finish();
            HttpRequest::new(HttpMethod::Post, endpoint)
                .header("Accept", "application/json")
                .raw_body(form.into_bytes(), "application/x-www-form-urlencoded")
        }
        OAuthUserInfoStyle::WechatQuery => {
            let mut query = form_urlencoded::Serializer::new(String::new());
            query.append_pair("access_token", &token.access_token);
            query.append_pair("openid", token.open_id.as_deref().unwrap_or_default());
            query.append_pair("lang", "zh_CN");
            HttpRequest::new(HttpMethod::Get, format!("{endpoint}?{}", query.finish()))
                .header("Accept", "application/json")
        }
        OAuthUserInfoStyle::WeiboQuery => {
            let uid = token
                .uid
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    Error::InvalidInput("Weibo user info requires the token uid".to_string())
                })?;
            let mut query = form_urlencoded::Serializer::new(String::new());
            query.append_pair("access_token", &token.access_token);
            query.append_pair("uid", uid);
            HttpRequest::new(HttpMethod::Get, format!("{endpoint}?{}", query.finish()))
                .header("Accept", "application/json")
        }
        OAuthUserInfoStyle::BaiduQuery => {
            let mut query = form_urlencoded::Serializer::new(String::new());
            query.append_pair("access_token", &token.access_token);
            HttpRequest::new(HttpMethod::Get, format!("{endpoint}?{}", query.finish()))
                .header("Accept", "application/json")
        }
        OAuthUserInfoStyle::Bearer
        | OAuthUserInfoStyle::None
        | OAuthUserInfoStyle::Qq
        | OAuthUserInfoStyle::Alipay => {
            let mut request = HttpRequest::new(HttpMethod::Get, endpoint)
                .header("Accept", "application/json")
                .header("Authorization", format!("Bearer {}", token.access_token));
            if config.provider_code == "github" {
                request = request.header("User-Agent", "sdkwork-open-libs");
            }
            if config.provider_code == "tiktok" {
                request = request.header("fields", "open_id,union_id,avatar_url,display_name");
            }
            request
        }
    };
    let response = transport.send(request).await?;
    let body = response.text_lossy();
    if !(200..300).contains(&response.status) {
        return Err(Error::provider(
            "OAUTH_USERINFO_HTTP_ERROR",
            format!(
                "oauth userinfo failed with status {}: {}",
                response.status,
                summarize(&body)
            ),
            Some(response.status),
        ));
    }
    serde_json::from_str(&body).map_err(|error| {
        Error::InvalidResponse(format!("parse oauth userinfo response failed: {error}"))
    })
}

async fn qq_identity_claims(
    config: &OAuthClientConfig,
    token: &OAuthToken,
    transport: Arc<dyn HttpTransport>,
) -> Result<Value> {
    let openid_url = {
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("access_token", &token.access_token);
        query.append_pair("fmt", "json");
        query.finish()
    };
    let request = HttpRequest::new(
        HttpMethod::Get,
        format!("https://graph.qq.com/oauth2.0/me?{openid_url}"),
    )
    .header("Accept", "application/json");
    let response = transport.send(request).await?;
    let body = response.text_lossy();
    if !(200..300).contains(&response.status) {
        return Err(Error::provider(
            "QQ_OPENID_HTTP_ERROR",
            format!(
                "QQ OAuth openid request failed with status {}: {}",
                response.status,
                summarize(&body)
            ),
            Some(response.status),
        ));
    }
    let openid_payload = parse_json_or_jsonp(&body)?;
    let openid = string_field(&openid_payload, &["openid", "open_id"]).ok_or_else(|| {
        Error::InvalidResponse("QQ OAuth openid response is missing openid".to_string())
    })?;
    let userinfo_endpoint = config
        .userinfo_endpoint
        .as_deref()
        .filter(|value| !value.is_empty())
        .unwrap_or("https://graph.qq.com/user/get_user_info");
    let query = {
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("access_token", &token.access_token);
        query.append_pair("oauth_consumer_key", &config.client_id);
        query.append_pair("openid", &openid);
        query.finish()
    };
    let request = HttpRequest::new(HttpMethod::Get, format!("{userinfo_endpoint}?{query}"))
        .header("Accept", "application/json");
    let response = transport.send(request).await?;
    let body = response.text_lossy();
    if !(200..300).contains(&response.status) {
        return Err(Error::provider(
            "QQ_USERINFO_HTTP_ERROR",
            format!(
                "QQ OAuth userinfo failed with status {}: {}",
                response.status,
                summarize(&body)
            ),
            Some(response.status),
        ));
    }
    let mut claims: Value = serde_json::from_str(&body).map_err(|error| {
        Error::InvalidResponse(format!("parse QQ OAuth userinfo response failed: {error}"))
    })?;
    if claims.get("ret").and_then(Value::as_i64).unwrap_or(0) != 0 {
        return Err(Error::provider(
            "QQ_OAUTH_USERINFO_REJECTED",
            summarize(&body),
            None,
        ));
    }
    if let Some(object) = claims.as_object_mut() {
        object.insert("openid".to_string(), Value::String(openid));
    }
    Ok(claims)
}

/// Parses a JSON body or a JSONP-style body containing one JSON object.
///
/// # Errors
///
/// Returns [`Error::InvalidResponse`] when no JSON object can be decoded.
pub fn parse_json_or_jsonp(body: &str) -> Result<Value> {
    if let Ok(value) = serde_json::from_str(body.trim()) {
        return Ok(value);
    }
    let start = body.find('{').ok_or_else(|| {
        Error::InvalidResponse("response does not contain a JSON object".to_string())
    })?;
    let end = body.rfind('}').ok_or_else(|| {
        Error::InvalidResponse("response does not contain a complete JSON object".to_string())
    })?;
    serde_json::from_str(&body[start..=end]).map_err(Error::from)
}

/// Resolves a WeChat mini-program login `js_code` into normalized claims.
///
/// # Errors
///
/// Returns transport, provider, or response errors.
pub async fn exchange_wechat_mini_program_code(
    config: &OAuthClientConfig,
    js_code: &str,
) -> Result<Value> {
    let token = exchange_authorization_code(config, js_code, "", None).await?;
    let mut claims = serde_json::Map::new();
    if let Some(open_id) = token.open_id {
        claims.insert("openid".to_string(), Value::String(open_id));
    }
    if let Some(union_id) = token.union_id {
        claims.insert("unionid".to_string(), Value::String(union_id));
    }
    if claims.is_empty() {
        return Err(Error::InvalidResponse(
            "WeChat mini program response is missing openid".to_string(),
        ));
    }
    Ok(Value::Object(claims))
}

/// Exchanges a WeChat mini-program phone code for the verified phone number.
///
/// # Errors
///
/// Returns transport, provider, or response errors.
pub async fn exchange_wechat_mini_program_phone_number(
    access_token: &str,
    phone_code: &str,
    api_base: &str,
    transport: Option<Arc<dyn HttpTransport>>,
) -> Result<String> {
    let transport = match transport {
        Some(transport) => transport,
        None => default_transport()?,
    };
    let base = api_base.trim_end_matches('/');
    let query = {
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("access_token", access_token);
        query.finish()
    };
    let url = format!("{base}/wxa/business/getuserphonenumber?{query}");
    let body = serde_json::json!({ "code": phone_code });
    let request = HttpRequest::new(HttpMethod::Post, url)
        .header("Accept", "application/json")
        .json_body(&body)?;
    let response = transport.send(request).await?;
    let text = response.text_lossy();
    if !(200..300).contains(&response.status) {
        return Err(Error::provider(
            "WECHAT_PHONE_HTTP_ERROR",
            format!(
                "WeChat mini program phone exchange failed with status {}: {}",
                response.status,
                summarize(&text)
            ),
            Some(response.status),
        ));
    }
    parse_wechat_mini_program_phone_response(&text)
}

/// Parses a WeChat mini-program phone response body into the verified phone number.
///
/// # Errors
///
/// Returns provider or response errors for non-zero `errcode` or missing phone data.
pub fn parse_wechat_mini_program_phone_response(text: &str) -> Result<String> {
    let value: Value = serde_json::from_str(text).map_err(|error| {
        Error::InvalidResponse(format!(
            "parse WeChat mini program phone response failed: {error}"
        ))
    })?;
    if let Some(error_code) = value.get("errcode").and_then(Value::as_i64) {
        if error_code != 0 {
            let message = value
                .get("errmsg")
                .and_then(Value::as_str)
                .unwrap_or("unknown WeChat error");
            return Err(Error::api(error_code, message));
        }
    }
    let phone_info = value
        .get("phone_info")
        .or_else(|| value.get("phoneInfo"))
        .ok_or_else(|| {
            Error::InvalidResponse("WeChat phone response is missing phone_info".to_string())
        })?;
    let phone = [
        "purePhoneNumber",
        "pure_phone_number",
        "phoneNumber",
        "phone_number",
    ]
    .iter()
    .find_map(|key| phone_info.get(*key).and_then(Value::as_str))
    .map(str::trim)
    .filter(|value| !value.is_empty())
    .ok_or_else(|| {
        Error::InvalidResponse("WeChat phone response is missing the phone number".to_string())
    })?;
    Ok(phone.to_string())
}

/// One RSA key of a JWKS document.
#[derive(Clone, Debug)]
pub struct Jwk {
    /// Key id when published.
    pub kid: Option<String>,
    /// Base64url-encoded modulus.
    pub n: String,
    /// Base64url-encoded exponent.
    pub e: String,
}

/// Returns the published JWKS endpoint for a provider code.
#[must_use]
pub fn provider_jwks_url(provider_code: &str) -> Option<&'static str> {
    builtin_provider(provider_code).and_then(|provider| provider.jwks_endpoint)
}

type JwksCache = Mutex<std::collections::HashMap<String, (Instant, Vec<Jwk>)>>;

fn jwks_cache() -> &'static JwksCache {
    static CACHE: OnceLock<JwksCache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

/// Fetches (or reuses for one hour) the provider's RSA signing keys.
///
/// # Errors
///
/// Returns configuration, transport, or JWKS parse errors.
pub async fn provider_signing_keys(provider_code: &str) -> Result<Vec<Jwk>> {
    let provider = provider_code.trim().to_ascii_lowercase();
    let url = provider_jwks_url(&provider).ok_or_else(|| {
        Error::Config(format!(
            "OIDC provider {provider} has no known JWKS endpoint"
        ))
    })?;
    if let Ok(cache) = jwks_cache().lock() {
        if let Some((fetched_at, keys)) = cache.get(&provider) {
            if fetched_at.elapsed() < Duration::from_secs(3600) {
                return Ok(keys.clone());
            }
        }
    }
    let transport = default_transport()?;
    let request = HttpRequest::new(HttpMethod::Get, url).header("Accept", "application/json");
    let response = transport.send(request).await?;
    let body = response.text_lossy();
    if !(200..300).contains(&response.status) {
        return Err(Error::provider(
            "JWKS_HTTP_ERROR",
            format!(
                "{provider} JWKS request failed with status {}",
                response.status
            ),
            Some(response.status),
        ));
    }
    let document: Value = serde_json::from_str(&body)
        .map_err(|_| Error::InvalidResponse("JWKS response is not valid JSON".to_string()))?;
    let keys = parse_jwks(&document)?;
    if let Ok(mut cache) = jwks_cache().lock() {
        cache.insert(provider, (Instant::now(), keys.clone()));
    }
    Ok(keys)
}

/// Extracts RSA keys from a JWKS document.
///
/// # Errors
///
/// Returns [`Error::InvalidResponse`] when the document has no usable RSA keys.
pub fn parse_jwks(document: &Value) -> Result<Vec<Jwk>> {
    let entries = document
        .get("keys")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::InvalidResponse("JWKS is missing its keys".to_string()))?;
    let mut keys = Vec::new();
    for entry in entries {
        if entry.get("kty").and_then(Value::as_str) != Some("RSA") {
            continue;
        }
        let Some(n) = entry.get("n").and_then(Value::as_str) else {
            continue;
        };
        let Some(e) = entry.get("e").and_then(Value::as_str) else {
            continue;
        };
        keys.push(Jwk {
            kid: entry.get("kid").and_then(Value::as_str).map(str::to_string),
            n: n.to_string(),
            e: e.to_string(),
        });
    }
    if keys.is_empty() {
        return Err(Error::InvalidResponse(
            "JWKS has no usable RSA keys".to_string(),
        ));
    }
    Ok(keys)
}

/// Verifies a compact RS256 JWT against a key set and returns its claims.
///
/// # Errors
///
/// Returns [`Error::Signature`] for any header, key, or signature failure.
pub fn verify_rs256_id_token(token: &str, keys: &[Jwk]) -> Result<Value> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use rsa::pkcs1v15::{Signature, VerifyingKey};
    use rsa::signature::Verifier;
    use rsa::{BigUint, RsaPublicKey};
    use sha2::Sha256;

    let mut segments = token.trim().split('.');
    let header_segment = segments.next().ok_or(Error::Signature)?;
    let payload_segment = segments.next().ok_or(Error::Signature)?;
    let signature_segment = segments.next().ok_or(Error::Signature)?;
    let decode = |segment: &str| -> Result<Value> {
        let decoded = URL_SAFE_NO_PAD.decode(segment).map_err(|_| {
            Error::InvalidResponse("JWT segment is not valid base64url".to_string())
        })?;
        serde_json::from_slice(&decoded)
            .map_err(|_| Error::InvalidResponse("JWT segment is not valid JSON".to_string()))
    };
    let header = decode(header_segment)?;
    if header.get("alg").and_then(Value::as_str) != Some("RS256") {
        return Err(Error::Signature);
    }
    let kid = header.get("kid").and_then(Value::as_str);
    let key = match kid {
        Some(kid) => keys.iter().find(|key| key.kid.as_deref() == Some(kid)),
        None => keys.first(),
    }
    .ok_or(Error::Signature)?;
    let modulus = URL_SAFE_NO_PAD
        .decode(&key.n)
        .map_err(|_| Error::InvalidResponse("JWK modulus is not valid base64url".to_string()))?;
    let exponent = URL_SAFE_NO_PAD
        .decode(&key.e)
        .map_err(|_| Error::InvalidResponse("JWK exponent is not valid base64url".to_string()))?;
    let public_key = RsaPublicKey::new(
        BigUint::from_bytes_be(&modulus),
        BigUint::from_bytes_be(&exponent),
    )
    .map_err(|_| Error::InvalidResponse("JWK is not a usable RSA public key".to_string()))?;
    let signature_bytes = URL_SAFE_NO_PAD.decode(signature_segment).map_err(|_| {
        Error::InvalidResponse("id_token signature is not valid base64url".to_string())
    })?;
    let signature = Signature::try_from(signature_bytes.as_slice()).map_err(|_| {
        Error::InvalidResponse("id_token signature has an invalid length".to_string())
    })?;
    let signing_input = format!("{header_segment}.{payload_segment}");
    VerifyingKey::<Sha256>::new(public_key)
        .verify(signing_input.as_bytes(), &signature)
        .map_err(|_| Error::Signature)?;
    decode(payload_segment)
}

/// Verifies a provider's OIDC `id_token` against its published JWKS and returns its claims.
///
/// # Errors
///
/// Returns configuration, transport, JWKS, or signature errors.
pub async fn verify_provider_id_token(provider_code: &str, id_token: &str) -> Result<Value> {
    let keys = provider_signing_keys(provider_code).await?;
    verify_rs256_id_token(id_token, &keys)
}

/// Decodes an OIDC `id_token` payload and validates its issuer, audience, and expiry claims.
///
/// This only inspects the payload; it does not verify the token signature. Call
/// [`verify_provider_id_token`] or [`verify_rs256_id_token`] first when the token
/// must be proven to come from the provider.
///
/// # Errors
///
/// Returns [`Error::InvalidResponse`] for a malformed base64url/JSON payload, an
/// invalid Apple issuer, an audience mismatch, or a missing/expired `exp` claim.
pub fn validate_id_token_claims(
    id_token: &str,
    provider_code: &str,
    client_id: &str,
) -> Result<Value> {
    let mut segments = id_token.trim().split('.');
    let Some(_header) = segments.next() else {
        return Err(Error::InvalidResponse(
            "OIDC id_token is malformed: missing payload".to_string(),
        ));
    };
    let Some(payload) = segments.next() else {
        return Err(Error::InvalidResponse(
            "OIDC id_token is malformed: missing payload".to_string(),
        ));
    };
    if payload.is_empty() {
        return Err(Error::InvalidResponse(
            "OIDC id_token is malformed: empty payload".to_string(),
        ));
    }
    let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .map_err(|_| {
            Error::InvalidResponse("OIDC id_token payload is not valid base64url".to_string())
        })?;
    let claims: Value = serde_json::from_slice(&decoded).map_err(|_| {
        Error::InvalidResponse("OIDC id_token payload is not valid JSON".to_string())
    })?;
    if !claims.is_object() {
        return Err(Error::InvalidResponse(
            "OIDC id_token payload is not a JSON object".to_string(),
        ));
    }
    if provider_code == "apple" && claims.get("iss").and_then(Value::as_str) != Some(APPLE_ISSUER) {
        return Err(Error::InvalidResponse(
            "Apple id_token issuer is invalid".to_string(),
        ));
    }
    let audience_matches = match claims.get("aud") {
        Some(Value::String(value)) => value == client_id,
        Some(Value::Array(values)) => values.iter().any(|value| value.as_str() == Some(client_id)),
        _ => false,
    };
    if !client_id.trim().is_empty() && !audience_matches {
        return Err(Error::InvalidResponse(
            "OIDC id_token audience does not match the OAuth client".to_string(),
        ));
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    match claims.get("exp").and_then(Value::as_u64) {
        Some(exp) if exp > now => {}
        Some(_) => {
            return Err(Error::InvalidResponse(
                "OIDC id_token has expired".to_string(),
            ));
        }
        None => {
            return Err(Error::InvalidResponse(
                "OIDC id_token is missing its expiry".to_string(),
            ));
        }
    }
    Ok(claims)
}
#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use serde_json::json;
    use std::sync::Arc;

    fn mock() -> Arc<MockTransport> {
        Arc::new(MockTransport::new())
    }

    /// Form serializers override the encoding callback with a non-`Sync`
    /// trait object. Any serializer kept alive across an await would make the
    /// returned future non-`Send` and break every axum handler that calls it.
    #[test]
    fn oauth_exchange_and_identity_futures_are_send() {
        fn assert_send<T: Send>(_: T) {}
        let transport = mock();
        for provider in ["wechat", "wechat_mini_program", "google", "qq"] {
            let config = OAuthClientConfig::new(provider, "client", "secret").expect("config");
            let token = OAuthToken::default();
            assert_send(exchange_authorization_code_with_transport(
                &config,
                "code",
                "https://app.example.com/cb",
                None,
                transport.clone(),
            ));
            assert_send(identity_claims_with_transport(
                &config,
                &token,
                transport.clone(),
            ));
            assert_send(exchange_wechat_mini_program_code(&config, "js-code"));
            assert_send(exchange_wechat_mini_program_phone_number(
                "token",
                "phone-code",
                "https://api.weixin.qq.com",
                Some(transport.clone()),
            ));
        }
    }

    #[test]
    fn registry_pins_builtin_endpoints_and_capabilities() {
        assert_eq!(builtin_providers().len(), 25);
        for provider in [
            "google",
            "github",
            "twitter",
            "facebook",
            "microsoft",
            "linkedin",
            "line",
            "discord",
            "slack",
            "tiktok",
            "amazon",
            "yahoo",
            "reddit",
            "paypal",
            "wechat",
            "wechat_open",
            "qq",
            "weibo",
            "baidu",
            "huawei",
            "douyin",
        ] {
            let descriptor = builtin_provider(provider).expect("descriptor");
            assert!(
                !descriptor.authorization_endpoint.is_empty(),
                "{provider} auth"
            );
            assert!(!descriptor.token_endpoint.is_empty(), "{provider} token");
            assert!(
                descriptor.userinfo_endpoint.is_some(),
                "{provider} userinfo"
            );
        }
        let apple = builtin_provider("apple").expect("apple");
        assert!(apple.userinfo_endpoint.is_none());
        assert!(apple.jwks_endpoint.is_some());
        let alipay = builtin_provider("alipay").expect("alipay");
        assert_eq!(alipay.userinfo_style, OAuthUserInfoStyle::Alipay);
        assert!(builtin_authorization_endpoint("wechat_mini_program").is_none());
        assert!(builtin_default_scopes("wechat_open").contains(&"snsapi_login".to_string()));
        assert!(builtin_provider("unknown-provider").is_none());
    }

    #[tokio::test]
    async fn exchanges_a_form_post_code_and_normalizes_the_token() {
        let transport = mock();
        transport
            .push_json(&json!({
                "access_token": "google-token",
                "expires_in": 3600,
                "scope": "openid email",
                "token_type": "Bearer",
                "refresh_token": "refresh-1"
            }))
            .expect("response");
        let config = OAuthClientConfig::new("google", "client-1", "secret-1").expect("config");
        let token = exchange_authorization_code_with_transport(
            &config,
            "auth-code",
            "https://app.example.com/cb",
            Some("verifier-1"),
            transport.clone(),
        )
        .await
        .expect("token");
        assert_eq!(token.access_token, "google-token");
        assert_eq!(token.granted_scope.as_deref(), Some("openid email"));
        assert_eq!(token.refresh_token.as_deref(), Some("refresh-1"));
        assert_eq!(token.expires_in, Some(3600));
        let request = transport.last_request().expect("request");
        assert_eq!(request.method, HttpMethod::Post);
        let body = String::from_utf8(request.body.expect("body")).expect("utf8");
        assert!(body.contains("client_id=client-1"));
        assert!(body.contains("client_secret=secret-1"));
        assert!(body.contains("code_verifier=verifier-1"));
    }

    #[tokio::test]
    async fn supports_basic_client_authentication_and_json_token_bodies() {
        let transport = mock();
        transport
            .push_json(&json!({ "access_token": "github-token" }))
            .expect("response");
        let config = OAuthClientConfig::new("github", "client-1", "secret-1")
            .expect("config")
            .with_client_auth_method("client_secret_basic");
        let token = exchange_authorization_code_with_transport(
            &config,
            "code-1",
            "https://app.example.com/cb",
            None,
            transport.clone(),
        )
        .await
        .expect("token");
        assert_eq!(token.access_token, "github-token");
        let request = transport.last_request().expect("request");
        let auth = request
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .map(|(_, value)| value.clone())
            .expect("authorization header");
        assert!(auth.starts_with("Basic "));
        let body = String::from_utf8(request.body.expect("body")).expect("utf8");
        assert!(!body.contains("client_secret="));

        let transport = mock();
        transport
            .push_json(&json!({ "data": { "access_token": "douyin-token", "open_id": "dy-open" } }))
            .expect("response");
        let config = OAuthClientConfig::new("douyin", "client-key", "secret-2").expect("config");
        let token = exchange_authorization_code_with_transport(
            &config,
            "code-2",
            "https://app.example.com/cb",
            None,
            transport.clone(),
        )
        .await
        .expect("token");
        assert_eq!(token.access_token, "douyin-token");
        assert_eq!(token.open_id.as_deref(), Some("dy-open"));
        let request = transport.last_request().expect("request");
        let body: Value = serde_json::from_slice(&request.body.expect("body")).expect("json");
        assert_eq!(body["client_key"], "client-key");
        assert_eq!(body["client_secret"], "secret-2");
    }

    #[tokio::test]
    async fn wechat_uses_query_parameters_and_returns_open_and_union_ids() {
        let transport = mock();
        transport
            .push_json(&json!({
                "access_token": "wx-token", "openid": "wx-open", "unionid": "wx-union",
                "scope": "snsapi_userinfo", "expires_in": 7200
            }))
            .expect("response");
        let mut config = OAuthClientConfig::new("wechat", "wx-app", "wx-secret").expect("config");
        config.token_endpoint = "https://api.weixin.qq.com/sns/oauth2/access_token".to_string();
        let token = exchange_authorization_code_with_transport(
            &config,
            "wx-code",
            "",
            None,
            transport.clone(),
        )
        .await
        .expect("token");
        assert_eq!(token.open_id.as_deref(), Some("wx-open"));
        assert_eq!(token.union_id.as_deref(), Some("wx-union"));
        let request = transport.last_request().expect("request");
        assert_eq!(request.method, HttpMethod::Get);
        assert!(request.url.contains("appid=wx-app"));
        assert!(request.url.contains("secret=wx-secret"));
        assert!(request.url.contains("code=wx-code"));
    }

    #[test]
    fn parses_form_encoded_and_weibo_tokens() {
        let github = parse_oauth_token_response(
            "access_token=ghs_123&scope=read:user&token_type=bearer",
            "github",
        )
        .expect("github token");
        assert_eq!(github.access_token, "ghs_123");
        assert_eq!(github.granted_scope.as_deref(), Some("read:user"));
        let weibo =
            parse_oauth_token_response(r#"{"access_token":"weibo-token","uid":"2088"}"#, "weibo")
                .expect("weibo token");
        assert_eq!(weibo.uid.as_deref(), Some("2088"));
        assert!(parse_oauth_token_response("not-json", "google").is_err());
    }

    #[tokio::test]
    async fn resolves_bearer_weibo_and_qq_identity_claims() {
        let transport = mock();
        transport
            .push_json(&json!({ "sub": "google-sub", "email": "user@example.com" }))
            .expect("response");
        let config = OAuthClientConfig::new("google", "client-1", "secret-1").expect("config");
        let token = OAuthToken {
            access_token: "google-token".to_string(),
            ..OAuthToken::default()
        };
        let claims = identity_claims_with_transport(&config, &token, transport.clone())
            .await
            .expect("claims");
        assert_eq!(claims["sub"], "google-sub");
        let request = transport.last_request().expect("request");
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer google-token")
        );

        let transport = mock();
        transport
            .push_json(&json!({ "idstr": "weibo-user", "screen_name": "Weibo User" }))
            .expect("response");
        let config = OAuthClientConfig::new("weibo", "weibo-app", "secret").expect("config");
        let token = OAuthToken {
            access_token: "weibo-token".to_string(),
            uid: Some("2088".to_string()),
            ..OAuthToken::default()
        };
        let claims = identity_claims_with_transport(&config, &token, transport.clone())
            .await
            .expect("claims");
        assert_eq!(claims["idstr"], "weibo-user");
        let request = transport.last_request().expect("request");
        assert!(request.url.contains("access_token=weibo-token"));
        assert!(request.url.contains("uid=2088"));

        let transport = mock();
        transport.push_response(
            200,
            b"callback( {\"openid\":\"qq-open\"} );".to_vec(),
            "application/json",
        );
        transport
            .push_json(&json!({ "ret": 0, "nickname": "QQ User" }))
            .expect("response");
        let config = OAuthClientConfig::new("qq", "qq-app", "secret").expect("config");
        let token = OAuthToken {
            access_token: "qq-token".to_string(),
            ..OAuthToken::default()
        };
        let claims = identity_claims_with_transport(&config, &token, transport.clone())
            .await
            .expect("claims");
        assert_eq!(claims["openid"], "qq-open");
        assert_eq!(claims["nickname"], "QQ User");
    }

    #[test]
    fn parses_the_wechat_mini_program_phone_response() {
        let phone = parse_wechat_mini_program_phone_response(
            r#"{"errcode":0,"errmsg":"ok","phone_info":{"phoneNumber":"+8613800008000","purePhoneNumber":"13800008000","countryCode":"86"}}"#,
        )
        .expect("phone");
        assert_eq!(phone, "13800008000");
        let error = parse_wechat_mini_program_phone_response(
            r#"{"errcode":40029,"errmsg":"invalid code"}"#,
        )
        .expect_err("provider error");
        assert!(error.to_string().contains("40029"));
        assert!(parse_wechat_mini_program_phone_response(r#"{"errcode":0}"#).is_err());
    }

    fn unsigned_oidc_token(payload: Value) -> String {
        use base64::engine::general_purpose::URL_SAFE_NO_PAD;
        format!(
            "{}.{}.{}",
            URL_SAFE_NO_PAD.encode(br#"{"alg":"ES256"}"#),
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&payload).expect("payload")),
            URL_SAFE_NO_PAD.encode(b"signature")
        )
    }

    #[test]
    fn validates_oidc_id_token_claims_and_rejects_bad_claims() {
        let exp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0)
            + 300;
        let token = unsigned_oidc_token(json!({
            "iss": APPLE_ISSUER,
            "aud": "com.example.web",
            "sub": "apple-sub-1",
            "email": "user@example.com",
            "exp": exp
        }));
        let claims = validate_id_token_claims(&token, "apple", "com.example.web").expect("claims");
        assert_eq!(claims["sub"], "apple-sub-1");
        assert_eq!(claims["email"], "user@example.com");

        let array_audience = unsigned_oidc_token(json!({
            "iss": APPLE_ISSUER,
            "aud": ["com.other.app", "com.example.web"],
            "exp": exp
        }));
        assert!(validate_id_token_claims(&array_audience, "apple", "com.example.web").is_ok());

        let wrong_issuer = unsigned_oidc_token(json!({
            "iss": "https://evil.example", "aud": "com.example.web", "exp": exp
        }));
        assert!(
            validate_id_token_claims(&wrong_issuer, "apple", "com.example.web")
                .expect_err("issuer")
                .to_string()
                .contains("issuer")
        );

        let wrong_audience = unsigned_oidc_token(json!({
            "iss": APPLE_ISSUER, "aud": "com.other.app", "exp": exp
        }));
        assert!(
            validate_id_token_claims(&wrong_audience, "apple", "com.example.web")
                .expect_err("audience")
                .to_string()
                .contains("audience")
        );

        let expired = unsigned_oidc_token(json!({
            "iss": APPLE_ISSUER, "aud": "com.example.web", "exp": 1
        }));
        assert!(
            validate_id_token_claims(&expired, "apple", "com.example.web")
                .expect_err("expired")
                .to_string()
                .contains("expired")
        );

        let missing_exp = unsigned_oidc_token(json!({
            "iss": APPLE_ISSUER, "aud": "com.example.web"
        }));
        assert!(validate_id_token_claims(&missing_exp, "apple", "com.example.web").is_err());
        assert!(validate_id_token_claims("not-a-jwt", "apple", "com.example.web").is_err());
    }

    #[test]
    #[test]
    fn verifies_a_signed_rs256_id_token_and_rejects_tampering() {
        use rsa::RsaPrivateKey;
        use rsa::pkcs1v15::{SigningKey, VerifyingKey};
        use rsa::signature::{SignatureEncoding, Signer, Verifier};
        use rsa::traits::PublicKeyParts;
        use sha2::Sha256;

        let mut rng = rand::thread_rng();
        let private = RsaPrivateKey::new(&mut rng, 2048).expect("key");
        let public = rsa::RsaPublicKey::from(&private);
        let encode = |value: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(value);
        let jwks = json!({
            "keys": [{
                "kty": "RSA", "kid": "key-1", "alg": "RS256",
                "n": encode(&public.n().to_bytes_be()),
                "e": encode(&public.e().to_bytes_be()),
            }]
        });
        let keys = parse_jwks(&jwks).expect("jwks");
        let header = encode(br#"{"alg":"RS256","kid":"key-1","typ":"JWT"}"#);
        let payload = encode(br#"{"sub":"apple-sub-1","iss":"https://appleid.apple.com"}"#);
        let signing_input = format!("{header}.{payload}");
        let signing_key = SigningKey::<Sha256>::new(private.clone());
        let signature = signing_key.sign(signing_input.as_bytes());
        let token = format!("{signing_input}.{}", encode(&signature.to_bytes()));
        let claims = verify_rs256_id_token(&token, &keys).expect("verified");
        assert_eq!(claims["sub"], "apple-sub-1");
        let verifying_key = VerifyingKey::<Sha256>::new(public);
        assert!(
            verifying_key
                .verify(signing_input.as_bytes(), &signature)
                .is_ok()
        );
        let mut segments: Vec<String> = token.split('.').map(str::to_string).collect();
        segments[1] = encode(br#"{"sub":"attacker"}"#);
        assert!(verify_rs256_id_token(&segments.join("."), &keys).is_err());
        assert!(verify_rs256_id_token("not-a-jwt", &keys).is_err());
    }
}

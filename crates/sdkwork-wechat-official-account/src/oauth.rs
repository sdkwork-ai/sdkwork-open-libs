//! Official account web OAuth APIs (direct and service-provider modes).

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::{Error, Query, Result, WechatApp};
use url::form_urlencoded;

const OAUTH_AUTHORIZE_URL: &str = "https://open.weixin.qq.com/connect/oauth2/authorize";
const OAUTH_ACCESS_TOKEN_PATH: &str = "/sns/oauth2/access_token";
const COMPONENT_OAUTH_ACCESS_TOKEN_PATH: &str = "/sns/oauth2/component/access_token";
const OAUTH_REFRESH_TOKEN_PATH: &str = "/sns/oauth2/refresh_token";
const COMPONENT_OAUTH_REFRESH_TOKEN_PATH: &str = "/sns/oauth2/component/refresh_token";
const OAUTH_USER_INFO_PATH: &str = "/sns/userinfo";
const OAUTH_AUTH_PATH: &str = "/sns/auth";

/// Web OAuth token response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OAuthToken {
    /// OAuth access token.
    #[serde(default)]
    pub access_token: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh token.
    #[serde(default)]
    pub refresh_token: String,
    /// User openid.
    #[serde(default)]
    pub openid: String,
    /// Authorized scope.
    #[serde(default)]
    pub scope: String,
    /// Unionid when available.
    #[serde(default)]
    pub unionid: Option<String>,
    /// Whether this is a snapshot user.
    #[serde(default)]
    pub is_snapshotuser: Option<i64>,
}

/// Web OAuth user profile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OAuthUserInfo {
    /// User openid.
    #[serde(default)]
    pub openid: String,
    /// Nickname.
    #[serde(default)]
    pub nickname: String,
    /// Sex.
    #[serde(default)]
    pub sex: i64,
    /// Language.
    #[serde(default)]
    pub language: Option<String>,
    /// City.
    #[serde(default)]
    pub city: String,
    /// Province.
    #[serde(default)]
    pub province: String,
    /// Country.
    #[serde(default)]
    pub country: String,
    /// Avatar URL.
    #[serde(default)]
    pub headimgurl: String,
    /// Granted privileges.
    #[serde(default)]
    pub privilege: Vec<String>,
    /// Unionid when available.
    #[serde(default)]
    pub unionid: Option<String>,
}

/// Official account web OAuth API.
#[derive(Clone, Debug)]
pub struct OAuthApi {
    app: WechatApp,
}

impl OAuthApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Builds the web authorization URL.
    ///
    /// Adds `component_appid` automatically in service-provider mode.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] for an empty redirect URI or state.
    pub fn authorize_url(&self, redirect_uri: &str, scope: &str, state: &str) -> Result<String> {
        if redirect_uri.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri must not be empty".to_string(),
            ));
        }
        if state.is_empty() {
            return Err(Error::InvalidInput("state must not be empty".to_string()));
        }
        let credentials = self.app.credentials();
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("appid", credentials.app_id());
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("response_type", "code");
        query.append_pair("scope", scope);
        query.append_pair("state", state);
        if let Some(component_app_id) = credentials.component_app_id() {
            query.append_pair("component_appid", component_app_id);
        }
        Ok(format!(
            "{OAUTH_AUTHORIZE_URL}?{}#wechat_redirect",
            query.finish()
        ))
    }

    /// Exchanges an OAuth code for an OAuth access token.
    pub async fn exchange_code(&self, code: &str) -> Result<OAuthToken> {
        let credentials = self.app.credentials();
        if let Some(secret) = credentials.app_secret() {
            let query = Query::new()
                .push("appid", credentials.app_id().to_string())
                .push("secret", secret.to_string())
                .push("code", code.to_string())
                .push("grant_type", "authorization_code");
            return self
                .app
                .api()
                .get_no_token(OAUTH_ACCESS_TOKEN_PATH, query)
                .await;
        }
        let component_app_id = credentials
            .component_app_id()
            .ok_or_else(|| Error::Config("component_app_id is missing".to_string()))?;
        let component_token = credentials
            .component_access_token()
            .await?
            .ok_or_else(|| Error::Token("component access token is unavailable".to_string()))?;
        let query = Query::new()
            .push("appid", credentials.app_id().to_string())
            .push("code", code.to_string())
            .push("grant_type", "authorization_code")
            .push("component_appid", component_app_id.to_string())
            .push("component_access_token", component_token);
        self.app
            .api()
            .get_no_token(COMPONENT_OAUTH_ACCESS_TOKEN_PATH, query)
            .await
    }

    /// Refreshes a web OAuth token.
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<OAuthToken> {
        let credentials = self.app.credentials();
        if let Some(secret) = credentials.app_secret() {
            let query = Query::new()
                .push("appid", credentials.app_id().to_string())
                .push("secret", secret.to_string())
                .push("grant_type", "refresh_token")
                .push("refresh_token", refresh_token.to_string());
            return self
                .app
                .api()
                .get_no_token(OAUTH_REFRESH_TOKEN_PATH, query)
                .await;
        }
        let component_app_id = credentials
            .component_app_id()
            .ok_or_else(|| Error::Config("component_app_id is missing".to_string()))?;
        let component_token = credentials
            .component_access_token()
            .await?
            .ok_or_else(|| Error::Token("component access token is unavailable".to_string()))?;
        let query = Query::new()
            .push("appid", credentials.app_id().to_string())
            .push("grant_type", "refresh_token")
            .push("refresh_token", refresh_token.to_string())
            .push("component_appid", component_app_id.to_string())
            .push("component_access_token", component_token);
        self.app
            .api()
            .get_no_token(COMPONENT_OAUTH_REFRESH_TOKEN_PATH, query)
            .await
    }

    /// Reads the OAuth user profile with an OAuth access token.
    pub async fn user_info(
        &self,
        oauth_access_token: &str,
        openid: &str,
        lang: Option<&str>,
    ) -> Result<OAuthUserInfo> {
        let query = Query::new()
            .push("access_token", oauth_access_token.to_string())
            .push("openid", openid.to_string())
            .push_opt("lang", lang.map(str::to_string));
        self.app
            .api()
            .get_no_token(OAUTH_USER_INFO_PATH, query)
            .await
    }

    /// Checks whether an OAuth access token is valid.
    pub async fn is_valid_access_token(
        &self,
        oauth_access_token: &str,
        openid: &str,
    ) -> Result<()> {
        let query = Query::new()
            .push("access_token", oauth_access_token.to_string())
            .push("openid", openid.to_string());
        let _: serde_json::Value = self.app.api().get_no_token(OAUTH_AUTH_PATH, query).await?;
        Ok(())
    }
}

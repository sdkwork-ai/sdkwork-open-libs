//! Mini program login and session APIs.

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::token::AccessToken;
use sdkwork_wechat_protocol::{Error, Query, Result, WechatApp};

const JSCODE2SESSION_PATH: &str = "/sns/jscode2session";
const COMPONENT_JSCODE2SESSION_PATH: &str = "/sns/component/jscode2session";
const CHECK_SESSION_PATH: &str = "/wxa/checksession";
const RESET_SESSION_PATH: &str = "/wxa/resetusersessionkey";

/// Login session facts returned by `jscode2session`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionInfo {
    /// User openid in this mini program.
    #[serde(default)]
    pub openid: String,
    /// Session key used for local encrypted-data decryption.
    #[serde(default)]
    pub session_key: String,
    /// Unionid when the mini program is bound to an open platform account.
    #[serde(default)]
    pub unionid: Option<String>,
}

/// Session key returned when resetting the login state.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionKeyInfo {
    /// New session key.
    #[serde(default)]
    pub session_key: String,
}

/// Mini program login/session API.
#[derive(Clone, Debug)]
pub struct AuthApi {
    app: WechatApp,
}

impl AuthApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Exchanges `wx.login` code for openid, session_key, and optional unionid.
    ///
    /// In service-provider mode the component `jscode2session` endpoint is used with the
    /// component access token; direct mode uses the app secret.
    pub async fn code2_session(&self, js_code: &str) -> Result<SessionInfo> {
        let credentials = self.app.credentials();
        if let Some(secret) = credentials.app_secret() {
            let query = Query::new()
                .push("appid", credentials.app_id().to_string())
                .push("secret", secret.to_string())
                .push("js_code", js_code.to_string())
                .push("grant_type", "authorization_code");
            return self
                .app
                .api()
                .get_no_token(JSCODE2SESSION_PATH, query)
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
            .push("js_code", js_code.to_string())
            .push("grant_type", "authorization_code")
            .push("component_appid", component_app_id.to_string())
            .push("component_access_token", component_token);
        self.app
            .api()
            .get_no_token(COMPONENT_JSCODE2SESSION_PATH, query)
            .await
    }

    /// Checks that the session key is still valid for the user.
    ///
    /// The caller computes `signature` as `HMAC-SHA256(session_key, "")`.
    pub async fn check_session(
        &self,
        openid: &str,
        signature: &str,
        sig_method: Option<&str>,
    ) -> Result<()> {
        let query = Query::new()
            .push("openid", openid.to_string())
            .push("signature", signature.to_string())
            .push(
                "sig_method",
                sig_method.unwrap_or("hmac-sha256").to_string(),
            );
        self.app.api().get_ack(CHECK_SESSION_PATH, query).await
    }

    /// Resets the user session key and returns the new key.
    pub async fn reset_session_key(
        &self,
        openid: &str,
        signature: &str,
        sig_method: Option<&str>,
    ) -> Result<SessionKeyInfo> {
        let query = Query::new()
            .push("openid", openid.to_string())
            .push("signature", signature.to_string())
            .push(
                "sig_method",
                sig_method.unwrap_or("hmac-sha256").to_string(),
            );
        self.app.api().get(RESET_SESSION_PATH, query).await
    }

    /// Returns the current application access token from the configured provider.
    pub async fn access_token(&self) -> Result<AccessToken> {
        let provider =
            self.app.api().token_provider().ok_or_else(|| {
                Error::Token("access token provider is not configured".to_string())
            })?;
        provider.access_token().await
    }
}

//! Mini program user APIs: phone number, encrypt key, and plugin open pid.

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::{Error, Query, Result, WechatApp};

const PHONE_NUMBER_PATH: &str = "/wxa/business/getuserphonenumber";
const USER_ENCRYPT_KEY_PATH: &str = "/wxa/business/getuserencryptkey";
const PLUGIN_OPEN_PID_PATH: &str = "/wxa/getpluginopenpid";

/// Data watermark attached to user data.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Watermark {
    /// Operation timestamp.
    #[serde(default)]
    pub timestamp: i64,
    /// Mini program app id.
    #[serde(default)]
    pub appid: String,
}

/// Phone number information returned by WeChat.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PhoneNumberInfo {
    /// Full phone number, including country code when present.
    #[serde(default, rename = "phoneNumber")]
    pub phone_number: String,
    /// Phone number without country code.
    #[serde(default, rename = "purePhoneNumber")]
    pub pure_phone_number: String,
    /// Country code.
    #[serde(default, rename = "countryCode")]
    pub country_code: String,
    /// Data watermark.
    #[serde(default)]
    pub watermark: Option<Watermark>,
}

#[derive(Deserialize)]
struct PhoneNumberResponse {
    #[serde(default)]
    phone_info: Option<PhoneNumberInfo>,
}

/// One user encrypt key version.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EncryptKeyInfo {
    /// Key material.
    #[serde(default)]
    pub encrypt_key: String,
    /// Key version.
    #[serde(default)]
    pub version: i64,
    /// Remaining lifetime in seconds.
    #[serde(default)]
    pub expire_in: i64,
}

/// Encrypt keys returned for a user.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserEncryptKeys {
    /// Available key versions.
    #[serde(default)]
    pub key_info_list: Vec<EncryptKeyInfo>,
}

/// Plugin open pid result.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginOpenPid {
    /// Open pid used by the plugin.
    #[serde(default)]
    pub openpid: String,
}

/// Mini program user API.
#[derive(Clone, Debug)]
pub struct UserApi {
    app: WechatApp,
}

impl UserApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Exchanges a `getPhoneNumber` code for the user phone number.
    pub async fn get_phone_number(
        &self,
        code: &str,
        openid: Option<&str>,
    ) -> Result<PhoneNumberInfo> {
        let mut body = serde_json::json!({ "code": code });
        if let Some(openid) = openid {
            if let Some(object) = body.as_object_mut() {
                object.insert(
                    "openid".to_string(),
                    serde_json::Value::String(openid.to_string()),
                );
            }
        }
        let response: PhoneNumberResponse = self
            .app
            .api()
            .post(PHONE_NUMBER_PATH, Query::new(), &body)
            .await?;
        response
            .phone_info
            .ok_or_else(|| Error::InvalidResponse("phone_info is missing".to_string()))
    }

    /// Fetches the user encrypt key list.
    pub async fn get_user_encrypt_key(
        &self,
        openid: &str,
        signature: &str,
        sig_method: Option<&str>,
    ) -> Result<UserEncryptKeys> {
        let query = Query::new()
            .push("openid", openid.to_string())
            .push("signature", signature.to_string())
            .push(
                "sig_method",
                sig_method.unwrap_or("hmac-sha256").to_string(),
            );
        self.app.api().get(USER_ENCRYPT_KEY_PATH, query).await
    }

    /// Exchanges a plugin code for the plugin user open pid.
    pub async fn get_plugin_open_pid(&self, code: &str) -> Result<PluginOpenPid> {
        let body = serde_json::json!({ "code": code });
        self.app
            .api()
            .post(PLUGIN_OPEN_PID_PATH, Query::new(), &body)
            .await
    }
}

//! Mini program content-security and risk-control APIs.

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const MSG_SEC_CHECK_PATH: &str = "/wxa/msg_sec_check";
const MEDIA_CHECK_ASYNC_PATH: &str = "/wxa/media_check_async";
const USER_RISK_RANK_PATH: &str = "/wxa/getuserriskrank";

/// Request for synchronous text content security checking.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MsgSecCheckRequest {
    /// Text to check (UTF-8, at most 2500 characters).
    pub content: String,
    /// Interface version, fixed to 2.
    pub version: u32,
    /// Scene: 1 profile, 2 comment, 3 forum, 4 social log.
    pub scene: u32,
    /// Openid of the user (must have visited the mini program within two hours).
    pub openid: String,
    /// Optional title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional nickname.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// Optional signature (profile scene only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

impl MsgSecCheckRequest {
    /// Builds a version-2 profile check request.
    #[must_use]
    pub fn new(content: impl Into<String>, openid: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            version: 2,
            scene: 1,
            openid: openid.into(),
            title: None,
            nickname: None,
            signature: None,
        }
    }
}

/// Overall security check result.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SecurityResult {
    /// Suggestion: `risky`, `pass`, or `review`.
    #[serde(default)]
    pub suggest: String,
    /// Hit label: 100 normal, 10001 advertising, 20001 politics, 20002 porn, etc.
    #[serde(default)]
    pub label: i64,
}

/// Detailed per-strategy check result.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SecurityDetail {
    /// Strategy name.
    #[serde(default)]
    pub strategy: String,
    /// Detail error code.
    #[serde(default)]
    pub errcode: i64,
    /// Suggestion string.
    #[serde(default)]
    pub suggest: String,
    /// Hit label.
    #[serde(default)]
    pub label: i64,
    /// Hit custom keyword.
    #[serde(default)]
    pub keyword: Option<String>,
    /// Confidence 0-100.
    #[serde(default)]
    pub prob: f64,
}

/// Response for text content security checking.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MsgSecCheckResponse {
    /// Overall result.
    #[serde(default)]
    pub result: Option<SecurityResult>,
    /// Detailed results.
    #[serde(default)]
    pub detail: Vec<SecurityDetail>,
    /// Request trace id.
    #[serde(default)]
    pub trace_id: Option<String>,
}

/// Request for asynchronous media content security checking.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MediaCheckRequest {
    /// Publicly downloadable media URL.
    pub media_url: String,
    /// Media type: 1 audio, 2 image.
    pub media_type: u32,
    /// Interface version, normally 2.
    pub version: u32,
    /// Scene: 1 profile, 2 comment, 3 forum, 4 social log.
    pub scene: u32,
    /// Openid of the submitting user.
    pub openid: String,
}

/// Response for asynchronous media security checking.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MediaCheckResponse {
    /// Request trace id used in the security callback.
    #[serde(default)]
    pub trace_id: String,
}

/// Request for user risk rank.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserRiskRankRequest {
    /// Openid of the user.
    pub openid: String,
    /// Scene: 0-4 (see official documentation).
    pub scene: u32,
    /// Client IP address.
    pub client_ip: String,
    /// Optional mini program app id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appid: Option<String>,
    /// Optional email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Optional mobile number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,
}

/// Response for user risk rank.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserRiskRankResponse {
    /// Risk rank from 0 (lowest) to 4 (highest).
    #[serde(default)]
    pub risk_rank: i64,
    /// Extra risk information.
    #[serde(default)]
    pub risk_info: Option<serde_json::Value>,
}

/// Mini program security API.
#[derive(Clone, Debug)]
pub struct SecurityApi {
    app: WechatApp,
}

impl SecurityApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Checks text content synchronously.
    pub async fn msg_sec_check(&self, request: &MsgSecCheckRequest) -> Result<MsgSecCheckResponse> {
        self.app
            .api()
            .post(MSG_SEC_CHECK_PATH, Query::new(), request)
            .await
    }

    /// Submits media for asynchronous security checking.
    pub async fn media_check_async(
        &self,
        request: &MediaCheckRequest,
    ) -> Result<MediaCheckResponse> {
        self.app
            .api()
            .post(MEDIA_CHECK_ASYNC_PATH, Query::new(), request)
            .await
    }

    /// Gets the user safety level.
    pub async fn get_user_risk_rank(
        &self,
        request: &UserRiskRankRequest,
    ) -> Result<UserRiskRankResponse> {
        self.app
            .api()
            .post(USER_RISK_RANK_PATH, Query::new(), request)
            .await
    }
}

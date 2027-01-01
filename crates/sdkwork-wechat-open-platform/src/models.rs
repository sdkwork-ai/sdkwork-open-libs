//! Request and response models for Open Platform third-party APIs.

use serde::{Deserialize, Serialize};

/// A pre-authorization code and its lifetime.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PreAuthCode {
    /// One-time pre-authorization code.
    #[serde(default)]
    pub pre_auth_code: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
}

/// Category wrapper for one granted permission.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FuncScopeCategory {
    /// WeChat permission scope category id.
    #[serde(default)]
    pub id: i64,
}

/// One granted permission scope.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FuncScopeInfo {
    /// Permission scope category.
    #[serde(default)]
    pub funcscope_category: FuncScopeCategory,
}

/// Authorization facts returned by `api_query_auth` and `api_get_authorizer_info`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuthorizationInfo {
    /// Authorizer application id.
    #[serde(default)]
    pub authorizer_appid: String,
    /// Authorizer access token.
    #[serde(default)]
    pub authorizer_access_token: String,
    /// Token lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh token; empty means the customer must re-authorize.
    #[serde(default)]
    pub authorizer_refresh_token: String,
    /// Permission scopes granted by the authorizer.
    #[serde(default)]
    pub func_info: Vec<FuncScopeInfo>,
    /// Grant time, when returned by authorization info endpoints.
    #[serde(default)]
    pub auth_time: Option<i64>,
}

/// Envelope returned by `api_query_auth`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QueryAuthResponse {
    /// Exchange result for the authorization code.
    #[serde(default)]
    pub authorization_info: AuthorizationInfo,
}

/// Generic `{ id }` type info object.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TypeInfo {
    /// WeChat type id.
    #[serde(default)]
    pub id: i64,
}

/// Authorizer account details.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuthorizerInfo {
    /// Display nickname.
    #[serde(default)]
    pub nick_name: Option<String>,
    /// Avatar URL.
    #[serde(default)]
    pub head_img: Option<String>,
    /// Account type.
    #[serde(default)]
    pub service_type_info: Option<TypeInfo>,
    /// Verification type.
    #[serde(default)]
    pub verify_type_info: Option<TypeInfo>,
    /// Original id (`gh_...` or mini program original id).
    #[serde(default)]
    pub user_name: Option<String>,
    /// WeChat alias.
    #[serde(default)]
    pub alias: Option<String>,
    /// Principal name.
    #[serde(default)]
    pub principal_name: Option<String>,
    /// QR code image URL.
    #[serde(default)]
    pub qrcode_url: Option<String>,
    /// Mini program introduction / signature.
    #[serde(default)]
    pub signature: Option<String>,
    /// Feature enablement flags.
    #[serde(default)]
    pub business_info: Option<serde_json::Value>,
    /// Mini program configuration, present for mini program authorizers.
    #[serde(default, rename = "MiniProgramInfo")]
    pub mini_program_info: Option<serde_json::Value>,
    /// Mini program registration type.
    #[serde(default)]
    pub register_type: Option<i64>,
    /// Whether the account is a mini program (1) or official account (0).
    #[serde(default)]
    pub open_store: Option<i64>,
    /// Permission scopes granted to the authorizer.
    #[serde(default)]
    pub func_info: Vec<FuncScopeInfo>,
}

/// Authorizer token pair returned by `api_authorizer_token`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuthorizerTokenResponse {
    /// Fresh authorizer access token.
    #[serde(default)]
    pub authorizer_access_token: String,
    /// Token lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Replacement refresh token; empty means the provider kept the old one.
    #[serde(default)]
    pub authorizer_refresh_token: String,
}

/// Envelope returned by `api_get_authorizer_info`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuthorizerInfoResponse {
    /// Authorizer account details.
    #[serde(default)]
    pub authorizer_info: Option<AuthorizerInfo>,
    /// Authorization facts.
    #[serde(default)]
    pub authorization_info: Option<AuthorizationInfo>,
}

/// One authorizer list entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuthorizerSummary {
    /// Authorizer application id.
    #[serde(default)]
    pub authorizer_appid: String,
    /// Refresh token for the authorizer.
    #[serde(default)]
    pub refresh_token: String,
    /// Authorization timestamp.
    #[serde(default)]
    pub auth_time: i64,
}

/// Envelope returned by `api_get_authorizer_list`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuthorizerListResponse {
    /// Total number of authorized accounts.
    #[serde(default)]
    pub total_count: i64,
    /// Page of authorized accounts.
    #[serde(default)]
    pub list: Vec<AuthorizerSummary>,
}

/// One authorizer option value.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuthorizerOption {
    /// Option name.
    #[serde(default)]
    pub option_name: String,
    /// Option value (usually a stringified integer).
    #[serde(default)]
    pub option_value: String,
}

/// Response body for setting an authorizer option.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SetAuthorizerOptionResponse {
    /// WeChat error code (zero on success).
    #[serde(default)]
    pub errcode: i64,
    /// WeChat error message.
    #[serde(default)]
    pub errmsg: String,
}

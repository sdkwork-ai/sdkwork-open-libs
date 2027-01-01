//! Alipay OAuth, trade, and notify models.

use serde::{Deserialize, Serialize};

/// Alipay user OAuth token.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayOAuthToken {
    /// OAuth access token.
    #[serde(default)]
    pub access_token: String,
    /// Alipay user id.
    #[serde(default)]
    pub user_id: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh token.
    #[serde(default)]
    pub refresh_token: String,
    /// Refresh-token lifetime in seconds.
    #[serde(default)]
    pub re_expires_in: u64,
    /// Authorization start timestamp.
    #[serde(default)]
    pub auth_start: Option<i64>,
}

/// ISV application authorization token (`app_auth_token`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayAppAuthToken {
    /// Token used to operate on behalf of a merchant.
    #[serde(default)]
    pub app_auth_token: String,
    /// Refresh token for the app authorization.
    #[serde(default)]
    pub app_refresh_token: String,
    /// Authorized merchant app id.
    #[serde(default)]
    pub auth_app_id: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh-token lifetime in seconds.
    #[serde(default)]
    pub re_expires_in: u64,
    /// Alipay user id of the authorizer.
    #[serde(default)]
    pub user_id: String,
}

/// Alipay user information returned by `alipay.user.info.share`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayUserInfo {
    /// Alipay user id.
    #[serde(default)]
    pub user_id: String,
    /// Avatar URL.
    #[serde(default)]
    pub avatar: String,
    /// Nickname.
    #[serde(default)]
    pub nick_name: String,
    /// Province.
    #[serde(default)]
    pub province: String,
    /// City.
    #[serde(default)]
    pub city: String,
    /// Gender.
    #[serde(default)]
    pub gender: String,
}

/// Request to create a QR-code payment.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradePrecreateRequest {
    /// Merchant order number.
    pub out_trade_no: String,
    /// Total amount in yuan as a decimal string (e.g. `"0.01"`).
    pub total_amount: String,
    /// Order subject.
    pub subject: String,
    /// Optional order description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Asynchronous notification URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_url: Option<String>,
    /// Timeout expression (e.g. `15m`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_express: Option<String>,
}

/// QR-code payment response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradePrecreateResponse {
    /// Merchant order number.
    #[serde(default)]
    pub out_trade_no: String,
    /// QR code content URL.
    #[serde(default)]
    pub qr_code: String,
}

/// Request for page/wap/app payment URL generation.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradePagePayRequest {
    /// Merchant order number.
    pub out_trade_no: String,
    /// Total amount in yuan as a decimal string.
    pub total_amount: String,
    /// Order subject.
    pub subject: String,
    /// Optional order description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Browser return URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    /// Asynchronous notification URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_url: Option<String>,
    /// H5 quit URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quit_url: Option<String>,
    /// Timeout expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_express: Option<String>,
}

/// Trade query response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradeQueryResponse {
    /// Trade status (`WAIT_BUYER_PAY`, `TRADE_SUCCESS`, `TRADE_FINISHED`, `TRADE_CLOSED`).
    #[serde(default)]
    pub trade_status: String,
    /// Alipay trade number.
    #[serde(default)]
    pub trade_no: String,
    /// Merchant order number.
    #[serde(default)]
    pub out_trade_no: String,
    /// Total amount.
    #[serde(default)]
    pub total_amount: String,
    /// Buyer login id.
    #[serde(default)]
    pub buyer_logon_id: Option<String>,
}

/// Request to refund a payment.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradeRefundRequest {
    /// Merchant order number (one of out_trade_no/trade_no is required).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_trade_no: Option<String>,
    /// Alipay trade number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_no: Option<String>,
    /// Refund amount in yuan as a decimal string.
    pub refund_amount: String,
    /// Merchant refund request number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_request_no: Option<String>,
    /// Refund reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_reason: Option<String>,
}

/// Refund response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradeRefundResponse {
    /// Alipay trade number.
    #[serde(default)]
    pub trade_no: String,
    /// Merchant order number.
    #[serde(default)]
    pub out_trade_no: String,
    /// Refund fee.
    #[serde(default)]
    pub refund_fee: String,
    /// Whether funds changed.
    #[serde(default)]
    pub fund_change: String,
    /// Refund payment time.
    #[serde(default)]
    pub gmt_refund_pay: Option<String>,
}

/// Verified asynchronous payment notification.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayNotify {
    /// Notification type.
    #[serde(default)]
    pub notify_type: Option<String>,
    /// Notification id.
    #[serde(default)]
    pub notify_id: Option<String>,
    /// App id.
    #[serde(default)]
    pub app_id: Option<String>,
    /// Merchant order number.
    #[serde(default)]
    pub out_trade_no: Option<String>,
    /// Alipay trade number.
    #[serde(default)]
    pub trade_no: Option<String>,
    /// Trade status.
    #[serde(default)]
    pub trade_status: Option<String>,
    /// Order amount.
    #[serde(default)]
    pub total_amount: Option<String>,
    /// Amount received.
    #[serde(default)]
    pub receipt_amount: Option<String>,
    /// Buyer id.
    #[serde(default)]
    pub buyer_id: Option<String>,
    /// Payment time.
    #[serde(default)]
    pub gmt_payment: Option<String>,
    /// Seller id.
    #[serde(default)]
    pub seller_id: Option<String>,
    /// Subject.
    #[serde(default)]
    pub subject: Option<String>,
}
/// Request to create an in-app/mini-program Alipay trade.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradeCreateRequest {
    /// Merchant order number.
    pub out_trade_no: String,
    /// Total amount in yuan as a decimal string.
    pub total_amount: String,
    /// Order subject.
    pub subject: String,
    /// Buyer Alipay user id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buyer_id: Option<String>,
    /// Buyer open id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buyer_open_id: Option<String>,
    /// Asynchronous notification URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_url: Option<String>,
    /// Timeout expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_express: Option<String>,
}

/// In-app/mini-program trade creation response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlipayTradeCreateResponse {
    /// Alipay trade number used by the client SDK.
    #[serde(default)]
    pub trade_no: String,
    /// Merchant order number.
    #[serde(default)]
    pub out_trade_no: String,
}

//! Provider-neutral payment request and result types.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::money::Money;

/// Normalized payment state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    /// Payment requires user action.
    RequiresAction,
    /// Waiting for payment.
    #[default]
    Pending,
    /// Payment succeeded.
    Succeeded,
    /// Payment failed.
    Failed,
    /// Payment closed or cancelled.
    Cancelled,
    /// Refunded fully.
    Refunded,
    /// Refunded partially.
    PartiallyRefunded,
    /// Provider state could not be mapped.
    Unknown,
}

/// Payment channel/scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentScene {
    /// Server-rendered QR code.
    #[default]
    QrCode,
    /// Desktop browser redirect.
    WebRedirect,
    /// Mobile H5 browser redirect.
    H5,
    /// Native mobile app SDK.
    MobileApp,
    /// Mini program in-app payment.
    MiniProgram,
    /// Tokenized wallet flow (Google Pay / Apple Pay).
    WalletToken,
}

/// Payment creation request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PaymentRequest {
    /// Merchant order number.
    pub out_trade_no: String,
    /// Amount.
    pub amount: Money,
    /// Order description.
    pub description: String,
    /// Asynchronous notification URL.
    pub notify_url: String,
    /// Browser return URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    /// Payer reference (openid, buyer id, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payer_reference: Option<String>,
    /// Client IP for H5 payments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_ip: Option<String>,
    /// Payment scene.
    pub scene: PaymentScene,
    /// Optional provider-specific metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
}

/// Payment creation result.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PaymentIntent {
    /// Provider name.
    pub provider: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Normalized state.
    pub status: PaymentStatus,
    /// WeChat-style prepay id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prepay_id: Option<String>,
    /// Redirect/payment URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_url: Option<String>,
    /// QR code content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_code: Option<String>,
    /// Optional provider-specific raw payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<Value>,
}

/// Payment query result.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PaymentQuery {
    /// Provider name.
    pub provider: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Normalized state.
    pub status: PaymentStatus,
    /// Provider transaction id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// Amount when reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Money>,
    /// Provider-specific raw payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<Value>,
}

/// Refund request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RefundRequest {
    /// Original merchant order number.
    pub out_trade_no: String,
    /// Merchant refund number.
    pub out_refund_no: String,
    /// Refund amount.
    pub amount: Money,
    /// Original order amount when required by the provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_amount: Option<Money>,
    /// Refund reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Refund result.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RefundResult {
    /// Provider name.
    pub provider: String,
    /// Merchant refund number.
    pub out_refund_no: String,
    /// Normalized state.
    pub status: PaymentStatus,
    /// Provider refund id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_id: Option<String>,
    /// Provider-specific raw payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<Value>,
}

/// Verified payment notification.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PaymentNotification {
    /// Provider name.
    pub provider: String,
    /// Provider event/id.
    pub event_id: String,
    /// Provider notification type.
    pub notification_type: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Provider transaction id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// Normalized state.
    pub status: PaymentStatus,
    /// Amount when reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Money>,
    /// Provider-specific raw payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<Value>,
}

//! Request and response models for WeChat Pay APIv3.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Order amount for creation requests.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrderAmount {
    /// Total amount in fen (cents).
    pub total: i64,
    /// Currency, normally `CNY`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Amount details returned by WeChat Pay.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransactionAmount {
    /// Order total in fen.
    #[serde(default)]
    pub total: Option<i64>,
    /// User-paid total in fen.
    #[serde(default)]
    pub payer_total: Option<i64>,
    /// Currency.
    #[serde(default)]
    pub currency: Option<String>,
    /// User-paid currency.
    #[serde(default)]
    pub payer_currency: Option<String>,
}

/// Payer identifiers. Direct mode uses `openid`; partner mode uses `sp_openid`/`sub_openid`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Payer {
    /// Direct-mode user openid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openid: Option<String>,
    /// Service-provider app openid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sp_openid: Option<String>,
    /// Sub-merchant app openid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_openid: Option<String>,
}

impl Payer {
    /// Builds a direct-mode payer.
    #[must_use]
    pub fn openid(openid: impl Into<String>) -> Self {
        Self {
            openid: Some(openid.into()),
            sp_openid: None,
            sub_openid: None,
        }
    }
}

/// H5 payment scene type.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct H5Info {
    /// Scene type, normally `Wap`.
    #[serde(rename = "type")]
    pub scene_type: String,
}

/// H5 payment scene information.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct H5SceneInfo {
    /// Client IP address.
    pub payer_client_ip: String,
    /// Device id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    /// Store information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_info: Option<Value>,
    /// H5 scene info.
    pub h5_info: H5Info,
}

/// Direct JSAPI/mini program order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct JsapiRequest {
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// Payer (openid).
    pub payer: Payer,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Scene information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_info: Option<Value>,
    /// Settlement information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_info: Option<Value>,
    /// Whether to provide an invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_fapiao: Option<bool>,
}

/// Direct Native order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NativeRequest {
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Scene information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_info: Option<Value>,
}

/// Direct APP order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AppRequest {
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Scene information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_info: Option<Value>,
    /// Settlement information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_info: Option<Value>,
}

/// Direct H5 order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct H5Request {
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// H5 scene information (required by WeChat).
    pub scene_info: H5SceneInfo,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Settlement information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_info: Option<Value>,
}

/// Partner JSAPI/mini program order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PartnerJsapiRequest {
    /// Sub-merchant id.
    pub sub_mchid: String,
    /// Sub-merchant app id, when using sub_openid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_appid: Option<String>,
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// Payer (`sp_openid` or `sub_openid`).
    pub payer: Payer,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Scene information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_info: Option<Value>,
    /// Settlement information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_info: Option<Value>,
}

/// Partner Native order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PartnerNativeRequest {
    /// Sub-merchant id.
    pub sub_mchid: String,
    /// Sub-merchant app id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_appid: Option<String>,
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Scene information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_info: Option<Value>,
}

/// Partner APP order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PartnerAppRequest {
    /// Sub-merchant id.
    pub sub_mchid: String,
    /// Sub-merchant app id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_appid: Option<String>,
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Scene information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_info: Option<Value>,
    /// Settlement information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_info: Option<Value>,
}

/// Partner H5 order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PartnerH5Request {
    /// Sub-merchant id.
    pub sub_mchid: String,
    /// Sub-merchant app id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_appid: Option<String>,
    /// Product description.
    pub description: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Payment notification URL.
    pub notify_url: String,
    /// Goods tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_tag: Option<String>,
    /// Order amount.
    pub amount: OrderAmount,
    /// H5 scene information.
    pub scene_info: H5SceneInfo,
    /// Extended order details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Settlement information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_info: Option<Value>,
}

/// Prepay response (`prepay_id`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrepayResponse {
    /// Prepay id.
    #[serde(default)]
    pub prepay_id: String,
}

/// Native order response (`code_url`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeResponse {
    /// Native QR code URL.
    #[serde(default)]
    pub code_url: String,
}

/// H5 order response (`h5_url`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct H5Response {
    /// H5 payment URL.
    #[serde(default)]
    pub h5_url: String,
}

/// Transaction query / notification fields.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TransactionResponse {
    /// App id.
    #[serde(default)]
    pub appid: Option<String>,
    /// Merchant id.
    #[serde(default)]
    pub mchid: Option<String>,
    /// Service-provider app id.
    #[serde(default)]
    pub sp_appid: Option<String>,
    /// Service-provider merchant id.
    #[serde(default)]
    pub sp_mchid: Option<String>,
    /// Sub-merchant app id.
    #[serde(default)]
    pub sub_appid: Option<String>,
    /// Sub-merchant id.
    #[serde(default)]
    pub sub_mchid: Option<String>,
    /// Merchant order number.
    #[serde(default)]
    pub out_trade_no: String,
    /// WeChat transaction id.
    #[serde(default)]
    pub transaction_id: Option<String>,
    /// Trade type.
    #[serde(default)]
    pub trade_type: Option<String>,
    /// Trade state.
    #[serde(default)]
    pub trade_state: Option<String>,
    /// Trade state description.
    #[serde(default)]
    pub trade_state_desc: Option<String>,
    /// Bank type.
    #[serde(default)]
    pub bank_type: Option<String>,
    /// Attached data.
    #[serde(default)]
    pub attach: Option<String>,
    /// Success time.
    #[serde(default)]
    pub success_time: Option<String>,
    /// Payer.
    #[serde(default)]
    pub payer: Option<Payer>,
    /// Amount.
    #[serde(default)]
    pub amount: Option<TransactionAmount>,
    /// Scene information.
    #[serde(default)]
    pub scene_info: Option<Value>,
    /// Promotion details.
    #[serde(default)]
    pub promotion_detail: Option<Value>,
}

/// Refund amount.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RefundAmount {
    /// Refund amount in fen.
    pub refund: i64,
    /// Original order amount in fen.
    pub total: i64,
    /// Currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Refund request (direct; partner adds `sub_mchid`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RefundRequest {
    /// Original merchant order number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_trade_no: Option<String>,
    /// Original WeChat transaction id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// Merchant refund number.
    pub out_refund_no: String,
    /// Refund reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Refund notification URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_url: Option<String>,
    /// Funds account (`AVAILABLE`, `UNSETTLED`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funds_account: Option<String>,
    /// Refund amount.
    pub amount: RefundAmount,
    /// Goods details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_detail: Option<Value>,
    /// Refund speed (`NORMAL`, `FAST`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
}

/// Refund response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RefundResponse {
    /// WeChat refund id.
    #[serde(default)]
    pub refund_id: String,
    /// Merchant refund number.
    #[serde(default)]
    pub out_refund_no: String,
    /// WeChat transaction id.
    #[serde(default)]
    pub transaction_id: Option<String>,
    /// Original merchant order number.
    #[serde(default)]
    pub out_trade_no: Option<String>,
    /// Refund channel.
    #[serde(default)]
    pub channel: Option<String>,
    /// User received account.
    #[serde(default)]
    pub user_received_account: Option<String>,
    /// Creation time.
    #[serde(default)]
    pub create_time: Option<String>,
    /// Refund status.
    #[serde(default)]
    pub status: Option<String>,
    /// Funds account.
    #[serde(default)]
    pub funds_account: Option<String>,
    /// Amount details.
    #[serde(default)]
    pub amount: Option<Value>,
}

/// Profit-sharing receiver.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProfitSharingReceiver {
    /// Receiver type (`MERCHANT_ID`, `PERSONAL_OPENID`).
    #[serde(rename = "type")]
    pub receiver_type: String,
    /// Receiver account.
    pub account: String,
    /// Sharing amount in fen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Receiver name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Relation type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation_type: Option<String>,
    /// Custom relation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_relation: Option<String>,
}

/// Profit-sharing order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProfitSharingRequest {
    /// Sub-merchant id.
    pub sub_mchid: String,
    /// WeChat transaction id.
    pub transaction_id: String,
    /// Merchant profit-sharing order number.
    pub out_order_no: String,
    /// Receivers.
    pub receivers: Vec<ProfitSharingReceiver>,
    /// Whether to unfreeze remaining funds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unfreeze_unsplit: Option<bool>,
}

/// Profit-sharing response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProfitSharingResponse {
    /// Merchant order number.
    #[serde(default)]
    pub out_order_no: String,
    /// WeChat order id.
    #[serde(default)]
    pub order_id: String,
    /// Status.
    #[serde(default)]
    pub status: String,
    /// Receivers.
    #[serde(default)]
    pub receivers: Vec<Value>,
}

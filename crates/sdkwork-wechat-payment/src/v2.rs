//! Legacy WeChat Pay APIv2 XML client with MD5/HMAC-SHA256 signing.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use hmac::{Hmac, Mac as _};
use md5::{Digest as _, Md5};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use sdkwork_wechat_protocol::config::DEFAULT_PAYMENT_BASE_URL;
use sdkwork_wechat_protocol::xml::{build_flat_xml, parse_flat_xml};
use sdkwork_wechat_protocol::{HttpMethod, HttpRequest, WechatConfig, WechatTransport};

use crate::error::{Error, Result};
use crate::sign::generate_nonce;

const UNIFIED_ORDER_PATH: &str = "/pay/unifiedorder";
const ORDER_QUERY_PATH: &str = "/pay/orderquery";
const CLOSE_ORDER_PATH: &str = "/pay/closeorder";
const REFUND_PATH: &str = "/secapi/pay/refund";
const REFUND_QUERY_PATH: &str = "/pay/refundquery";

/// APIv2 signature algorithm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum V2SignType {
    /// MD5 (legacy default).
    #[default]
    Md5,
    /// HMAC-SHA256.
    HmacSha256,
}

/// APIv2 merchant configuration.
#[derive(Clone)]
pub struct V2Credentials {
    /// Official account / mini program app id.
    pub app_id: String,
    /// Direct merchant id or service-provider `sp_mchid`.
    pub mch_id: String,
    /// APIv2 secret key.
    pub api_key: String,
    /// Service-provider sub-merchant id, when in partner mode.
    pub sub_mch_id: Option<String>,
    /// Service-provider sub-app id.
    pub sub_app_id: Option<String>,
    /// Signature algorithm.
    pub sign_type: V2SignType,
    /// API origin.
    pub base_url: String,
}

impl fmt::Debug for V2Credentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("V2Credentials")
            .field("app_id", &self.app_id)
            .field("mch_id", &self.mch_id)
            .field("sub_mch_id", &self.sub_mch_id)
            .field("sign_type", &self.sign_type)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl V2Credentials {
    /// Creates direct-merchant APIv2 credentials.
    #[must_use]
    pub fn new(
        app_id: impl Into<String>,
        mch_id: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            mch_id: mch_id.into(),
            api_key: api_key.into(),
            sub_mch_id: None,
            sub_app_id: None,
            sign_type: V2SignType::Md5,
            base_url: DEFAULT_PAYMENT_BASE_URL.to_string(),
        }
    }

    /// Creates service-provider APIv2 credentials.
    #[must_use]
    pub fn partner(
        app_id: impl Into<String>,
        mch_id: impl Into<String>,
        api_key: impl Into<String>,
        sub_mch_id: impl Into<String>,
    ) -> Self {
        let mut credentials = Self::new(app_id, mch_id, api_key);
        credentials.sub_mch_id = Some(sub_mch_id.into());
        credentials
    }

    /// Sets the signature algorithm.
    #[must_use]
    pub fn with_sign_type(mut self, sign_type: V2SignType) -> Self {
        self.sign_type = sign_type;
        self
    }

    /// Sets the sub-app id.
    #[must_use]
    pub fn with_sub_app_id(mut self, sub_app_id: impl Into<String>) -> Self {
        self.sub_app_id = Some(sub_app_id.into());
        self
    }

    /// Replaces the API origin.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }
}

/// APIv2 unified-order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct V2UnifiedOrderRequest {
    /// Product description (XML field `body`).
    pub body: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Total amount in fen.
    pub total_fee: i64,
    /// Client IP address.
    pub spbill_create_ip: String,
    /// Notification URL.
    pub notify_url: String,
    /// Trade type (`JSAPI`, `NATIVE`, `APP`, `MWEB`).
    pub trade_type: String,
    /// Direct-mode user openid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openid: Option<String>,
    /// Partner-mode sub-user openid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_openid: Option<String>,
    /// Native product id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Attached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Expiry time (`yyyyMMddHHmmss`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_expire: Option<String>,
}

/// APIv2 unified-order response.
#[derive(Clone, Debug, Default)]
pub struct V2UnifiedOrderResponse {
    /// Prepay id for JSAPI/APP.
    pub prepay_id: String,
    /// Trade type.
    pub trade_type: String,
    /// Native code URL.
    pub code_url: String,
    /// H5 payment URL.
    pub mweb_url: String,
    /// All response fields.
    pub raw: BTreeMap<String, String>,
}

/// APIv2 order query request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct V2OrderQuery {
    /// Merchant order number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_trade_no: Option<String>,
    /// WeChat transaction id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

/// APIv2 order query response.
#[derive(Clone, Debug, Default)]
pub struct V2OrderQueryResponse {
    /// Trade state.
    pub trade_state: String,
    /// Trade state description.
    pub trade_state_desc: String,
    /// WeChat transaction id.
    pub transaction_id: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Total fee in fen.
    pub total_fee: Option<i64>,
    /// All response fields.
    pub raw: BTreeMap<String, String>,
}

/// APIv2 close-order request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct V2CloseOrder {
    /// Merchant order number.
    pub out_trade_no: String,
}

/// APIv2 refund request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct V2RefundRequest {
    /// Merchant order number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_trade_no: Option<String>,
    /// WeChat transaction id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// Merchant refund number.
    pub out_refund_no: String,
    /// Original total fee in fen.
    pub total_fee: i64,
    /// Refund fee in fen.
    pub refund_fee: i64,
    /// Refund description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_desc: Option<String>,
    /// Refund notification URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_url: Option<String>,
}

/// APIv2 refund response.
#[derive(Clone, Debug, Default)]
pub struct V2RefundResponse {
    /// WeChat refund id.
    pub refund_id: String,
    /// Merchant refund number.
    pub out_refund_no: String,
    /// WeChat transaction id.
    pub transaction_id: String,
    /// Merchant order number.
    pub out_trade_no: String,
    /// Refund fee in fen.
    pub refund_fee: Option<i64>,
    /// All response fields.
    pub raw: BTreeMap<String, String>,
}

/// APIv2 refund query request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct V2RefundQuery {
    /// Merchant refund number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_refund_no: Option<String>,
    /// Merchant order number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_trade_no: Option<String>,
    /// WeChat transaction id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// WeChat refund id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_id: Option<String>,
}

/// APIv2 refund query response.
#[derive(Clone, Debug, Default)]
pub struct V2RefundQueryResponse {
    /// First refund status.
    pub refund_status_0: String,
    /// All response fields.
    pub raw: BTreeMap<String, String>,
}

/// Verified APIv2 payment notification.
#[derive(Clone, Debug, Default)]
pub struct V2Notify {
    /// Return code (`SUCCESS`).
    pub return_code: String,
    /// Result code (`SUCCESS`).
    pub result_code: String,
    /// App id.
    pub app_id: String,
    /// Merchant id.
    pub mch_id: String,
    /// Sub-merchant id.
    pub sub_mch_id: Option<String>,
    /// User openid.
    pub openid: Option<String>,
    /// Sub-user openid.
    pub sub_openid: Option<String>,
    /// Transaction id.
    pub transaction_id: Option<String>,
    /// Merchant order number.
    pub out_trade_no: Option<String>,
    /// Total fee in fen.
    pub total_fee: Option<i64>,
    /// Payment completion time.
    pub time_end: Option<String>,
    /// All fields.
    pub raw: BTreeMap<String, String>,
}

/// APIv2 XML client.
#[derive(Clone)]
pub struct V2PaymentClient {
    credentials: V2Credentials,
    transport: Arc<dyn WechatTransport>,
}

impl V2PaymentClient {
    /// Creates an APIv2 client with a transport.
    #[must_use]
    pub fn new(credentials: V2Credentials, transport: Arc<dyn WechatTransport>) -> Self {
        Self {
            credentials,
            transport,
        }
    }

    /// Creates an APIv2 client with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Protocol`] when the HTTP client cannot be constructed.
    pub fn with_reqwest(credentials: V2Credentials) -> Result<Self> {
        let transport: Arc<dyn WechatTransport> =
            Arc::new(sdkwork_wechat_protocol::transport::ReqwestTransport::new(
                WechatConfig::default().timeout,
            )?);
        Ok(Self::new(credentials, transport))
    }

    /// Returns the credentials.
    #[must_use]
    pub fn credentials(&self) -> &V2Credentials {
        &self.credentials
    }

    fn base_fields(&self) -> BTreeMap<String, String> {
        let mut fields = BTreeMap::new();
        fields.insert("appid".to_string(), self.credentials.app_id.clone());
        fields.insert("mch_id".to_string(), self.credentials.mch_id.clone());
        fields.insert("nonce_str".to_string(), generate_nonce(32));
        if let Some(sub_mch_id) = &self.credentials.sub_mch_id {
            fields.insert("sub_mch_id".to_string(), sub_mch_id.clone());
        }
        if let Some(sub_app_id) = &self.credentials.sub_app_id {
            fields.insert("sub_appid".to_string(), sub_app_id.clone());
        }
        if self.credentials.sign_type == V2SignType::HmacSha256 {
            fields.insert("sign_type".to_string(), "HMAC-SHA256".to_string());
        }
        fields
    }

    fn sign_fields(&self, fields: &BTreeMap<String, String>) -> Result<String> {
        let mut pairs: Vec<String> = fields
            .iter()
            .filter(|(key, value)| key.as_str() != "sign" && !value.is_empty())
            .map(|(key, value)| format!("{key}={value}"))
            .collect();
        pairs.sort();
        let signing = format!("{}&key={}", pairs.join("&"), self.credentials.api_key);
        match self.credentials.sign_type {
            V2SignType::Md5 => Ok(hex::encode_upper(Md5::digest(signing.as_bytes()))),
            V2SignType::HmacSha256 => {
                let mut mac =
                    Hmac::<Sha256>::new_from_slice(self.credentials.api_key.as_bytes())
                        .map_err(|_| Error::Config("invalid APIv2 key for HMAC".to_string()))?;
                mac.update(signing.as_bytes());
                Ok(hex::encode_upper(mac.finalize().into_bytes()))
            }
        }
    }

    async fn send_xml(
        &self,
        path: &str,
        fields: BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, String>> {
        let mut fields = fields;
        let signature = self.sign_fields(&fields)?;
        fields.insert("sign".to_string(), signature);
        let ordered: Vec<(&str, String)> = fields
            .iter()
            .map(|(key, value)| (key.as_str(), value.clone()))
            .collect();
        let xml = build_flat_xml(&ordered);
        let url = format!(
            "{}{}",
            self.credentials.base_url.trim_end_matches('/'),
            path
        );
        let request = HttpRequest::new(HttpMethod::Post, url)
            .header("Accept", "text/xml")
            .raw_body(xml.into_bytes(), "text/xml");
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Api {
                status: response.status,
                code: "HTTP_ERROR".to_string(),
                message: String::from_utf8_lossy(&response.body)
                    .chars()
                    .take(512)
                    .collect(),
            });
        }
        let text = String::from_utf8(response.body)
            .map_err(|_| Error::Crypto("APIv2 response is not UTF-8".to_string()))?;
        let map = parse_flat_xml(&text)?;
        let return_code = map
            .get("return_code")
            .map(String::as_str)
            .unwrap_or_default();
        if return_code != "SUCCESS" {
            return Err(Error::Api {
                status: 200,
                code: return_code.to_string(),
                message: map.get("return_msg").cloned().unwrap_or_default(),
            });
        }
        let Some(signature) = map.get("sign") else {
            return Err(Error::Signature);
        };
        let expected = self.sign_fields(&map)?;
        if !signature.eq_ignore_ascii_case(&expected) {
            return Err(Error::Signature);
        }
        let result_code = map
            .get("result_code")
            .map(String::as_str)
            .unwrap_or_default();
        if result_code != "SUCCESS" {
            return Err(Error::Api {
                status: 200,
                code: map.get("err_code").cloned().unwrap_or_default(),
                message: map.get("err_code_des").cloned().unwrap_or_default(),
            });
        }
        Ok(map)
    }

    /// Calls unified order.
    ///
    /// # Errors
    ///
    /// Returns transport, signing, signature, or WeChat API errors.
    pub async fn unified_order(
        &self,
        request: &V2UnifiedOrderRequest,
    ) -> Result<V2UnifiedOrderResponse> {
        let mut fields = self.base_fields();
        fields.insert("body".to_string(), request.body.clone());
        fields.insert("out_trade_no".to_string(), request.out_trade_no.clone());
        fields.insert("total_fee".to_string(), request.total_fee.to_string());
        fields.insert(
            "spbill_create_ip".to_string(),
            request.spbill_create_ip.clone(),
        );
        fields.insert("notify_url".to_string(), request.notify_url.clone());
        fields.insert("trade_type".to_string(), request.trade_type.clone());
        if let Some(openid) = &request.openid {
            fields.insert("openid".to_string(), openid.clone());
        }
        if let Some(sub_openid) = &request.sub_openid {
            fields.insert("sub_openid".to_string(), sub_openid.clone());
        }
        if let Some(product_id) = &request.product_id {
            fields.insert("product_id".to_string(), product_id.clone());
        }
        if let Some(attach) = &request.attach {
            fields.insert("attach".to_string(), attach.clone());
        }
        if let Some(time_expire) = &request.time_expire {
            fields.insert("time_expire".to_string(), time_expire.clone());
        }
        let map = self.send_xml(UNIFIED_ORDER_PATH, fields).await?;
        Ok(V2UnifiedOrderResponse {
            prepay_id: get(&map, "prepay_id"),
            trade_type: get(&map, "trade_type"),
            code_url: get(&map, "code_url"),
            mweb_url: get(&map, "mweb_url"),
            raw: map,
        })
    }

    /// Queries an order.
    pub async fn order_query(&self, request: &V2OrderQuery) -> Result<V2OrderQueryResponse> {
        let mut fields = self.base_fields();
        if let Some(out_trade_no) = &request.out_trade_no {
            fields.insert("out_trade_no".to_string(), out_trade_no.clone());
        }
        if let Some(transaction_id) = &request.transaction_id {
            fields.insert("transaction_id".to_string(), transaction_id.clone());
        }
        let map = self.send_xml(ORDER_QUERY_PATH, fields).await?;
        Ok(V2OrderQueryResponse {
            trade_state: get(&map, "trade_state"),
            trade_state_desc: get(&map, "trade_state_desc"),
            transaction_id: get(&map, "transaction_id"),
            out_trade_no: get(&map, "out_trade_no"),
            total_fee: map.get("total_fee").and_then(|value| value.parse().ok()),
            raw: map,
        })
    }

    /// Closes an order.
    pub async fn close_order(&self, request: &V2CloseOrder) -> Result<()> {
        let mut fields = self.base_fields();
        fields.insert("out_trade_no".to_string(), request.out_trade_no.clone());
        let _ = self.send_xml(CLOSE_ORDER_PATH, fields).await?;
        Ok(())
    }

    /// Applies for a refund. WeChat requires a client certificate for this endpoint.
    pub async fn refund(&self, request: &V2RefundRequest) -> Result<V2RefundResponse> {
        let mut fields = self.base_fields();
        if let Some(out_trade_no) = &request.out_trade_no {
            fields.insert("out_trade_no".to_string(), out_trade_no.clone());
        }
        if let Some(transaction_id) = &request.transaction_id {
            fields.insert("transaction_id".to_string(), transaction_id.clone());
        }
        fields.insert("out_refund_no".to_string(), request.out_refund_no.clone());
        fields.insert("total_fee".to_string(), request.total_fee.to_string());
        fields.insert("refund_fee".to_string(), request.refund_fee.to_string());
        if let Some(refund_desc) = &request.refund_desc {
            fields.insert("refund_desc".to_string(), refund_desc.clone());
        }
        if let Some(notify_url) = &request.notify_url {
            fields.insert("notify_url".to_string(), notify_url.clone());
        }
        let map = self.send_xml(REFUND_PATH, fields).await?;
        Ok(V2RefundResponse {
            refund_id: get(&map, "refund_id"),
            out_refund_no: get(&map, "out_refund_no"),
            transaction_id: get(&map, "transaction_id"),
            out_trade_no: get(&map, "out_trade_no"),
            refund_fee: map.get("refund_fee").and_then(|value| value.parse().ok()),
            raw: map,
        })
    }

    /// Queries a refund.
    pub async fn refund_query(&self, request: &V2RefundQuery) -> Result<V2RefundQueryResponse> {
        let mut fields = self.base_fields();
        if let Some(out_refund_no) = &request.out_refund_no {
            fields.insert("out_refund_no".to_string(), out_refund_no.clone());
        }
        if let Some(out_trade_no) = &request.out_trade_no {
            fields.insert("out_trade_no".to_string(), out_trade_no.clone());
        }
        if let Some(transaction_id) = &request.transaction_id {
            fields.insert("transaction_id".to_string(), transaction_id.clone());
        }
        if let Some(refund_id) = &request.refund_id {
            fields.insert("refund_id".to_string(), refund_id.clone());
        }
        let map = self.send_xml(REFUND_QUERY_PATH, fields).await?;
        Ok(V2RefundQueryResponse {
            refund_status_0: get(&map, "refund_status_0"),
            raw: map,
        })
    }

    /// Verifies and parses an APIv2 payment notification.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] for a bad signature, [`Error::Api`] for a failed result,
    /// or XML/serialization errors.
    pub fn parse_notify(&self, xml: &str) -> Result<V2Notify> {
        let map = parse_flat_xml(xml)?;
        let return_code = get(&map, "return_code");
        if return_code != "SUCCESS" {
            return Err(Error::Api {
                status: 200,
                code: return_code,
                message: get(&map, "return_msg"),
            });
        }
        let signature = map.get("sign").cloned().ok_or(Error::Signature)?;
        let expected = self.sign_fields(&map)?;
        if !signature.eq_ignore_ascii_case(&expected) {
            return Err(Error::Signature);
        }
        let result_code = get(&map, "result_code");
        if result_code != "SUCCESS" {
            return Err(Error::Api {
                status: 200,
                code: get(&map, "err_code"),
                message: get(&map, "err_code_des"),
            });
        }
        Ok(V2Notify {
            return_code,
            result_code,
            app_id: get(&map, "appid"),
            mch_id: get(&map, "mch_id"),
            sub_mch_id: map.get("sub_mch_id").cloned(),
            openid: map.get("openid").cloned(),
            sub_openid: map.get("sub_openid").cloned(),
            transaction_id: map.get("transaction_id").cloned(),
            out_trade_no: map.get("out_trade_no").cloned(),
            total_fee: map.get("total_fee").and_then(|value| value.parse().ok()),
            time_end: map.get("time_end").cloned(),
            raw: map,
        })
    }
}

fn get(map: &BTreeMap<String, String>, key: &str) -> String {
    map.get(key).cloned().unwrap_or_default()
}

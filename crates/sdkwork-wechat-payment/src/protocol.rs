//! WeChat Pay APIv3 checkout paths, SDK invocation parameters, and response helpers.

use serde_json::{Value, json};

/// Native QR transaction endpoint.
pub const TRANSACTION_NATIVE_PATH: &str = "/v3/pay/transactions/native";
/// JSAPI/mini-program transaction endpoint.
pub const TRANSACTION_JSAPI_PATH: &str = "/v3/pay/transactions/jsapi";
/// H5 transaction endpoint.
pub const TRANSACTION_H5_PATH: &str = "/v3/pay/transactions/h5";
/// App transaction endpoint.
pub const TRANSACTION_APP_PATH: &str = "/v3/pay/transactions/app";
/// Domestic refund endpoint.
pub const DOMESTIC_REFUND_PATH: &str = "/v3/refund/domestic/refunds";

/// Maps a control-plane product key to the WeChat Pay transaction endpoint.
#[must_use]
pub fn pay_path_for_key(method_key: &str) -> Option<&'static str> {
    match method_key {
        "wechat_native" | "wechat_pay" | "wechat" => Some(TRANSACTION_NATIVE_PATH),
        "wechat_jsapi" => Some(TRANSACTION_JSAPI_PATH),
        "wechat_h5" => Some(TRANSACTION_H5_PATH),
        "wechat_app" => Some(TRANSACTION_APP_PATH),
        _ => None,
    }
}

/// Builds the transaction query path for one merchant order number.
#[must_use]
pub fn transaction_query_path(out_trade_no: &str, mch_id: &str) -> String {
    format!("/v3/pay/transactions/out-trade-no/{out_trade_no}?mchid={mch_id}")
}

/// Builds the transaction close path for one merchant order number.
#[must_use]
pub fn transaction_close_path(out_trade_no: &str) -> String {
    format!("/v3/pay/transactions/out-trade-no/{out_trade_no}/close")
}

/// Builds the refund query path for one merchant refund number.
#[must_use]
pub fn refund_query_path(out_refund_no: &str) -> String {
    format!("{DOMESTIC_REFUND_PATH}/{out_refund_no}")
}

/// Builds the JSAPI invocation signing string.
#[must_use]
pub fn jsapi_pay_sign_payload(app_id: &str, timestamp: &str, nonce: &str, package: &str) -> String {
    format!("{app_id}\n{timestamp}\n{nonce}\n{package}\n")
}

/// Builds the App SDK invocation signing string (`prepay_id` is bare).
#[must_use]
pub fn app_pay_sign_payload(app_id: &str, timestamp: &str, nonce: &str, prepay_id: &str) -> String {
    format!("{app_id}\n{timestamp}\n{nonce}\n{prepay_id}\n")
}

/// Builds the JSAPI `wx.requestPayment` invocation parameters.
#[must_use]
pub fn jsapi_invoke_params(
    app_id: &str,
    prepay_id: &str,
    timestamp: &str,
    nonce: &str,
    pay_sign: &str,
) -> Value {
    json!({
        "appId": app_id,
        "timeStamp": timestamp,
        "nonceStr": nonce,
        "package": format!("prepay_id={prepay_id}"),
        "signType": "RSA",
        "paySign": pay_sign,
    })
}

/// Builds the App SDK `PayReq` invocation parameters.
#[must_use]
pub fn app_invoke_params(
    app_id: &str,
    mch_id: &str,
    prepay_id: &str,
    timestamp: &str,
    nonce: &str,
    sign: &str,
) -> Value {
    json!({
        "appid": app_id,
        "partnerid": mch_id,
        "prepayid": prepay_id,
        "package": "Sign=WXPay",
        "noncestr": nonce,
        "timestamp": timestamp,
        "sign": sign,
    })
}

/// Normalized fields extracted from a WeChat Pay APIv3 response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeChatPayOperationResponse {
    /// Resource id chosen from the response's scenario-specific id fields.
    pub native_id: String,
    /// Trade/refund status (`trade_state` or `status`) when reported.
    pub raw_status: Option<String>,
}

/// Extracts the id and status from a WeChat Pay APIv3 response.
///
/// # Errors
///
/// Returns an error message when no supported id field is present.
pub fn parse_operation_response(response: &Value) -> Result<WeChatPayOperationResponse, String> {
    let native_id = response
        .get("id")
        .and_then(Value::as_str)
        .or_else(|| response.get("refund_id").and_then(Value::as_str))
        .or_else(|| response.get("out_trade_no").and_then(Value::as_str))
        .or_else(|| response.get("out_refund_no").and_then(Value::as_str))
        .or_else(|| response.get("prepay_id").and_then(Value::as_str))
        .or_else(|| response.get("code_url").and_then(Value::as_str))
        .or_else(|| response.get("h5_url").and_then(Value::as_str))
        .map(str::to_owned)
        .ok_or_else(|| "WeChat Pay response is missing id".to_string())?;
    Ok(WeChatPayOperationResponse {
        native_id,
        raw_status: response
            .get("trade_state")
            .or_else(|| response.get("status"))
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

/// Parses the webhook event id from a raw body.
#[must_use]
pub fn webhook_event_id(body: &[u8]) -> Option<String> {
    serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|payload| payload.get("id").and_then(Value::as_str).map(str::to_owned))
}

/// Returns whether a WeChat Pay unix timestamp is within tolerance of `now`.
#[must_use]
pub fn webhook_timestamp_is_fresh(timestamp: &str, now: u64, tolerance_seconds: u64) -> bool {
    timestamp
        .trim()
        .parse::<u64>()
        .map(|timestamp| now.abs_diff(timestamp) <= tolerance_seconds)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_product_keys_and_builds_checkout_paths() {
        assert_eq!(
            pay_path_for_key("wechat_pay"),
            Some(TRANSACTION_NATIVE_PATH)
        );
        assert_eq!(
            pay_path_for_key("wechat_native"),
            Some(TRANSACTION_NATIVE_PATH)
        );
        assert_eq!(
            pay_path_for_key("wechat_jsapi"),
            Some(TRANSACTION_JSAPI_PATH)
        );
        assert_eq!(pay_path_for_key("wechat_h5"), Some(TRANSACTION_H5_PATH));
        assert_eq!(pay_path_for_key("wechat_app"), Some(TRANSACTION_APP_PATH));
        assert_eq!(pay_path_for_key("wechat_mini_program"), None);
        assert_eq!(
            transaction_query_path("OT-1", "1900000109"),
            "/v3/pay/transactions/out-trade-no/OT-1?mchid=1900000109"
        );
        assert_eq!(
            transaction_close_path("OT-1"),
            "/v3/pay/transactions/out-trade-no/OT-1/close"
        );
        assert_eq!(
            refund_query_path("RF-1"),
            "/v3/refund/domestic/refunds/RF-1"
        );
    }

    #[test]
    fn builds_sdk_invocation_payloads() {
        assert_eq!(
            jsapi_pay_sign_payload("wx-appid", "1720000000", "nonce-1", "prepay_id=wx-prepay-1"),
            "wx-appid\n1720000000\nnonce-1\nprepay_id=wx-prepay-1\n"
        );
        assert_eq!(
            app_pay_sign_payload("wx-appid", "1720000000", "nonce-1", "wx-prepay-1"),
            "wx-appid\n1720000000\nnonce-1\nwx-prepay-1\n"
        );
        let jsapi =
            jsapi_invoke_params("wx-appid", "wx-prepay-1", "1720000000", "nonce-1", "sign-1");
        assert_eq!(jsapi["appId"], json!("wx-appid"));
        assert_eq!(jsapi["package"], json!("prepay_id=wx-prepay-1"));
        assert_eq!(jsapi["signType"], json!("RSA"));
        let app = app_invoke_params(
            "wx-appid",
            "1900000109",
            "wx-prepay-1",
            "1720000000",
            "nonce-1",
            "sign-1",
        );
        assert_eq!(app["partnerid"], json!("1900000109"));
        assert_eq!(app["package"], json!("Sign=WXPay"));
    }

    #[test]
    fn parses_operation_responses_and_webhook_metadata() {
        let parsed =
            parse_operation_response(&json!({"prepay_id": "wx-prepay-1", "trade_state": "NOTPAY"}));
        assert!(parsed.is_ok());
        if let Ok(parsed) = parsed {
            assert_eq!(parsed.native_id, "wx-prepay-1");
            assert_eq!(parsed.raw_status.as_deref(), Some("NOTPAY"));
        }
        assert!(parse_operation_response(&json!({})).is_err());
        assert_eq!(
            webhook_event_id(br#"{"id":"evt_1"}"#).as_deref(),
            Some("evt_1")
        );
        assert!(webhook_event_id(b"not json").is_none());
        assert!(webhook_timestamp_is_fresh("1720000000", 1720000100, 300));
        assert!(!webhook_timestamp_is_fresh("not-a-time", 1720000000, 300));
    }
}

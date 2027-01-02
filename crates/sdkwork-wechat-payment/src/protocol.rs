//! WeChat Pay APIv3 checkout paths, SDK invocation parameters, and response helpers.

use serde_json::{Value, json};

use crate::sign::PlatformVerifier;

/// Builds the canonical APIv3 request signing payload.
#[must_use]
pub fn request_sign_payload(
    method: &str,
    path: &str,
    timestamp: &str,
    nonce: &str,
    body: &str,
) -> String {
    format!("{method}\n{path}\n{timestamp}\n{nonce}\n{body}\n")
}

/// Builds the WeChat Pay APIv3 Authorization header from a request signature.
#[must_use]
pub fn authorization_header(
    mch_id: &str,
    serial_no: &str,
    nonce: &str,
    timestamp: &str,
    signature: &str,
) -> String {
    format!(
        "WECHATPAY2-SHA256-RSA2048 mchid=\"{mch_id}\",nonce_str=\"{nonce}\",signature=\"{signature}\",timestamp=\"{timestamp}\",serial_no=\"{serial_no}\""
    )
}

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

/// Required signature metadata from a WeChat Pay APIv3 response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResponseSignatureHeaders {
    /// `Wechatpay-Timestamp` header value.
    pub timestamp: String,
    /// `Wechatpay-Nonce` header value.
    pub nonce: String,
    /// `Wechatpay-Signature` header value.
    pub signature: String,
    /// `Wechatpay-Serial` header value when present.
    pub serial: Option<String>,
}

/// Extracts the signature headers from a WeChat Pay APIv3 response.
///
/// # Errors
///
/// Returns an error message when timestamp, nonce, or signature is missing.
pub fn parse_response_signature_headers(
    headers: &[(String, String)],
) -> Result<ResponseSignatureHeaders, String> {
    let header = |name: &str| {
        headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    let timestamp = header("wechatpay-timestamp");
    let nonce = header("wechatpay-nonce");
    let signature = header("wechatpay-signature");
    let missing = [
        ("wechatpay-timestamp", timestamp.is_none()),
        ("wechatpay-nonce", nonce.is_none()),
        ("wechatpay-signature", signature.is_none()),
    ]
    .into_iter()
    .filter_map(|(name, missing)| missing.then_some(name))
    .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!(
            "WeChat Pay response is missing required signature headers: {}",
            missing.join(", ")
        ));
    }
    Ok(ResponseSignatureHeaders {
        timestamp: timestamp.unwrap_or_default(),
        nonce: nonce.unwrap_or_default(),
        signature: signature.unwrap_or_default(),
        serial: header("wechatpay-serial"),
    })
}

/// Validates response signature headers/serial/body and builds the signed payload.
///
/// Returns `(signing_payload, signature)` for the caller's platform verifier.
///
/// # Errors
///
/// Returns an error message when headers are missing, the serial does not
/// match, or the body is not UTF-8.
pub fn signed_response_payload(
    headers: &[(String, String)],
    configured_serial: Option<&str>,
    body: &[u8],
) -> Result<(String, String), String> {
    let headers = parse_response_signature_headers(headers)?;
    if let Some(configured) = configured_serial {
        match headers.serial.as_deref() {
            Some(header_serial) if header_serial == configured => {}
            Some(_) => {
                return Err(
                    "WeChat Pay response wechatpay-serial does not match the configured verification serial"
                        .to_string(),
                );
            }
            None => {
                return Err(
                    "WeChat Pay response header wechatpay-serial is required when a verification serial is configured"
                        .to_string(),
                );
            }
        }
    }
    let body = std::str::from_utf8(body)
        .map_err(|error| format!("WeChat Pay response body must be UTF-8: {error}"))?;
    Ok((
        format!("{}\n{}\n{body}\n", headers.timestamp, headers.nonce),
        headers.signature,
    ))
}

/// Verifies a WeChat Pay APIv3 response signature and configured serial.
///
/// # Errors
///
/// Returns an error message when headers/serial/body validation fails or the
/// RSA signature does not verify.
pub fn verify_signed_response(
    verifier: &PlatformVerifier,
    configured_serial: Option<&str>,
    headers: &[(String, String)],
    body: &[u8],
) -> Result<(), String> {
    let (payload, signature) = signed_response_payload(headers, configured_serial, body)?;
    verifier
        .verify(&payload, &signature)
        .map_err(|_| "WeChat Pay response signature verification failed".to_string())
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
    fn builds_request_signatures_and_authorization_headers() {
        assert_eq!(
            request_sign_payload(
                "POST",
                "/v3/pay/transactions/native",
                "1720000000",
                "nonce-1",
                "{\"a\":1}"
            ),
            "POST\n/v3/pay/transactions/native\n1720000000\nnonce-1\n{\"a\":1}\n"
        );
        assert_eq!(
            authorization_header("1900000109", "SERIAL", "nonce-1", "1720000000", "sign-1"),
            "WECHATPAY2-SHA256-RSA2048 mchid=\"1900000109\",nonce_str=\"nonce-1\",signature=\"sign-1\",timestamp=\"1720000000\",serial_no=\"SERIAL\""
        );
    }

    #[test]
    fn parses_response_signature_headers_and_rejects_missing() {
        let headers = vec![
            ("Wechatpay-Timestamp".to_string(), "1720000000".to_string()),
            ("Wechatpay-Nonce".to_string(), "nonce-1".to_string()),
            ("Wechatpay-Signature".to_string(), "sign-1".to_string()),
            ("Wechatpay-Serial".to_string(), "SERIAL".to_string()),
        ];
        let parsed = parse_response_signature_headers(&headers);
        assert!(parsed.is_ok());
        if let Ok(parsed) = parsed {
            assert_eq!(parsed.timestamp, "1720000000");
            assert_eq!(parsed.nonce, "nonce-1");
            assert_eq!(parsed.signature, "sign-1");
            assert_eq!(parsed.serial.as_deref(), Some("SERIAL"));
        }
        let error = parse_response_signature_headers(&[]).err();
        assert!(error.is_some_and(|message| message.contains("wechatpay-timestamp")));
    }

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

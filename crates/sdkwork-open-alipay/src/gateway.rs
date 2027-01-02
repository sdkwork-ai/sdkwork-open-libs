//! Alipay open-gateway response envelopes, notify forms, and redirect products.

use std::collections::BTreeMap;
use std::fmt;

use chrono::{DateTime, Utc};
use serde_json::{Map, Value, json};

/// `alipay.trade.precreate` method name for scan-to-pay products.
pub const METHOD_TRADE_PRECREATE: &str = "alipay.trade.precreate";
/// `alipay.trade.page.pay` method name for PC website payments.
pub const METHOD_TRADE_PAGE_PAY: &str = "alipay.trade.page.pay";
/// `alipay.trade.wap.pay` method name for mobile website payments.
pub const METHOD_TRADE_WAP_PAY: &str = "alipay.trade.wap.pay";
/// `alipay.trade.app.pay` method name for app payments.
pub const METHOD_TRADE_APP_PAY: &str = "alipay.trade.app.pay";
/// `alipay.trade.create` method name for JSAPI payments.
pub const METHOD_TRADE_CREATE: &str = "alipay.trade.create";
/// Product code required by `alipay.trade.page.pay`.
pub const PRODUCT_FAST_INSTANT_TRADE_PAY: &str = "FAST_INSTANT_TRADE_PAY";
/// Product code required by `alipay.trade.wap.pay`.
pub const PRODUCT_QUICK_WAP_WAY: &str = "QUICK_WAP_WAY";

/// Maps a control-plane product key to the Alipay OpenAPI method and its redirect response field.
#[must_use]
pub fn method_for_key(method_key: &str) -> (&'static str, Option<&'static str>) {
    match method_key {
        "alipay" | "alipay_qr" => (METHOD_TRADE_PRECREATE, Some("qr_code")),
        "alipay_pc" => (METHOD_TRADE_PAGE_PAY, None),
        "alipay_wap" => (METHOD_TRADE_WAP_PAY, None),
        "alipay_app" => (METHOD_TRADE_APP_PAY, None),
        "alipay_jsapi" => (METHOD_TRADE_CREATE, None),
        _ => (METHOD_TRADE_PRECREATE, Some("qr_code")),
    }
}

/// Error for an Alipay gateway response whose code is not `10000`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlipayResponseError {
    method: String,
    response_code: String,
    message: String,
}

impl AlipayResponseError {
    /// Returns the Alipay method that failed.
    #[must_use]
    pub fn method(&self) -> &str {
        &self.method
    }

    /// Returns the vendor response code (`code` or `code/sub_code`).
    #[must_use]
    pub fn response_code(&self) -> &str {
        &self.response_code
    }

    /// Returns the vendor error message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for AlipayResponseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Alipay {} failed ({}): {}",
            self.method, self.response_code, self.message
        )
    }
}

impl std::error::Error for AlipayResponseError {}

/// Unwraps the method response envelope and rejects non-`10000` gateway codes.
///
/// # Errors
///
/// Returns the vendor code and message when the gateway did not succeed.
pub fn unwrap_response_payload(method: &str, payload: Value) -> Result<Value, AlipayResponseError> {
    let response_key = format!("{}_response", method.replace('.', "_"));
    let response = payload.get(&response_key).cloned().unwrap_or(payload);
    let code = response
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or("10000");
    if code != "10000" {
        let sub_code = response
            .get("sub_code")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty());
        let message = response
            .get("sub_msg")
            .or_else(|| response.get("msg"))
            .and_then(Value::as_str)
            .unwrap_or("Alipay request failed");
        let response_code = sub_code
            .map(|sub_code| format!("{code}/{sub_code}"))
            .unwrap_or_else(|| code.to_owned());
        return Err(AlipayResponseError {
            method: method.to_owned(),
            response_code,
            message: message.to_owned(),
        });
    }
    Ok(response)
}

/// Inputs for one Alipay trade `biz_content` object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlipayTradeBizContent<'a> {
    /// Control-plane product key (`alipay_qr`, `alipay_pc`, `alipay_wap`, `alipay_app`, `alipay_jsapi`).
    pub method_key: &'a str,
    /// Merchant order number (`out_trade_no`).
    pub out_trade_no: &'a str,
    /// Decimal total amount at the currency scale.
    pub total_amount: &'a str,
    /// Human-readable subject.
    pub subject: &'a str,
    /// Tenant id written to `passback_params` when present.
    pub tenant_id: Option<&'a str>,
    /// Asynchronous notify URL.
    pub notify_url: Option<&'a str>,
    /// Browser return URL for page/wap products.
    pub return_url: Option<&'a str>,
    /// Buyer openid for `alipay_jsapi`.
    pub buyer_id: Option<&'a str>,
    /// Relative timeout expression such as `15m`.
    pub timeout_express: Option<&'a str>,
}

/// Builds `biz_content` for the given Alipay trade product.
///
/// # Errors
///
/// Returns a message when the product key is unsupported or `alipay_jsapi`
/// is missing its buyer id.
pub fn build_trade_biz_content(input: &AlipayTradeBizContent<'_>) -> Result<Value, String> {
    let mut biz_content = json!({
        "out_trade_no": input.out_trade_no,
        "total_amount": input.total_amount,
        "subject": input.subject,
    });
    if let Some(tenant_id) = input.tenant_id {
        biz_content["passback_params"] = json!(format!("tenant_id={tenant_id}"));
    }
    if let Some(notify_url) = input.notify_url {
        biz_content["notify_url"] = json!(notify_url);
    }
    if let Some(timeout_express) = input.timeout_express {
        biz_content["timeout_express"] = json!(timeout_express);
    }
    match input.method_key {
        "alipay" | "alipay_qr" => {}
        "alipay_pc" => {
            biz_content["product_code"] = json!(PRODUCT_FAST_INSTANT_TRADE_PAY);
            if let Some(return_url) = input.return_url {
                biz_content["return_url"] = json!(return_url);
            }
        }
        "alipay_wap" => {
            biz_content["product_code"] = json!(PRODUCT_QUICK_WAP_WAY);
            if let Some(return_url) = input.return_url {
                biz_content["return_url"] = json!(return_url);
            }
        }
        "alipay_app" => {}
        "alipay_jsapi" => {
            let buyer_id = input.buyer_id.ok_or_else(|| {
                "alipay_jsapi requires metadata.buyer_id (buyer's openid)".to_string()
            })?;
            biz_content["buyer_id"] = json!(buyer_id);
        }
        other => {
            return Err(format!("unsupported alipay method_key: {other}"));
        }
    }
    Ok(biz_content)
}

/// Formats an expiry timestamp as an Alipay `timeout_express` (`Nm`) value.
///
/// # Errors
///
/// Returns a message when `expires_at` is not RFC 3339, is in the past, or is
/// less than one minute in the future.
pub fn timeout_express_until(
    expires_at: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Option<String>, String> {
    let Some(expires_at) = expires_at.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let expires_at = DateTime::parse_from_rfc3339(expires_at)
        .map_err(|_| "expires_at must be an RFC3339 timestamp".to_string())?;
    let remaining_seconds = (expires_at.with_timezone(&Utc) - now).num_seconds();
    if remaining_seconds <= 0 {
        return Err("expires_at must be in the future".to_string());
    }
    if remaining_seconds < 60 {
        return Err("expires_at must be at least one minute in the future".to_string());
    }
    let minutes = remaining_seconds / 60;
    Ok(Some(format!("{minutes}m")))
}

/// Normalized fields from an Alipay operation response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlipayOperationResponse {
    /// Trade/refund/notify identifier.
    pub native_id: String,
    /// Refund/trade status or message fallback when allowed.
    pub raw_status: Option<String>,
}

/// Extracts the trade id and status from an Alipay operation response.
///
/// `allow_message_status` controls whether `msg` can stand in for a status on
/// non-refund-query operations.
///
/// # Errors
///
/// Returns a message when no trade/refund/notify id is present.
pub fn parse_operation_response(
    response: &Value,
    allow_message_status: bool,
) -> Result<AlipayOperationResponse, String> {
    let native_id = response
        .get("trade_no")
        .and_then(Value::as_str)
        .or_else(|| response.get("out_trade_no").and_then(Value::as_str))
        .or_else(|| response.get("notify_id").and_then(Value::as_str))
        .ok_or_else(|| "Alipay response is missing trade id".to_string())?
        .to_owned();
    let raw_status = response
        .get("refund_status")
        .or_else(|| response.get("trade_status"))
        .and_then(Value::as_str)
        .or_else(|| {
            allow_message_status
                .then(|| response.get("msg").and_then(Value::as_str))
                .flatten()
        })
        .map(str::to_owned);
    Ok(AlipayOperationResponse {
        native_id,
        raw_status,
    })
}

/// Parses a percent-encoded Alipay notify form body.
///
/// # Errors
///
/// Returns a message when the body is not UTF-8 or a percent escape decodes to
/// invalid UTF-8.
pub fn parse_form_fields(body: &[u8]) -> Result<Vec<(String, String)>, String> {
    let body = std::str::from_utf8(body)
        .map_err(|error| format!("Alipay form body must be UTF-8: {error}"))?;
    body.split('&')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            Ok((
                percent_decode_component(key)?,
                percent_decode_component(value)?,
            ))
        })
        .collect()
}

/// Decodes one Alipay form component, treating `+` as a space.
///
/// # Errors
///
/// Returns a message when the decoded bytes are not valid UTF-8.
pub fn percent_decode_component(value: &str) -> Result<String, String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let high = (bytes[index + 1] as char).to_digit(16);
                let low = (bytes[index + 2] as char).to_digit(16);
                if let (Some(high), Some(low)) = (high, low) {
                    decoded.push(((high << 4) | low) as u8);
                    index += 3;
                } else {
                    decoded.push(b'%');
                    index += 1;
                }
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).map_err(|error| format!("Alipay percent escape is invalid: {error}"))
}

/// Returns the first value for a form field name.
#[must_use]
pub fn form_field_value(fields: &[(String, String)], key: &str) -> Option<String> {
    fields
        .iter()
        .find(|(field_key, _)| field_key == key)
        .map(|(_, value)| value.to_owned())
}

/// Builds the canonical Alipay notify signature payload.
///
/// `sign` and `sign_type` are excluded along with empty values, and the
/// remaining fields are sorted by name.
#[must_use]
pub fn canonical_form_payload(fields: &[(String, String)]) -> String {
    let mut pairs = fields
        .iter()
        .filter(|(key, value)| key != "sign" && key != "sign_type" && !value.is_empty())
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect::<Vec<_>>();
    pairs.sort_unstable_by(|left, right| left.0.cmp(right.0));
    pairs
        .into_iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

/// Converts parsed notify form fields into a JSON object.
#[must_use]
pub fn form_fields_to_json(fields: &[(String, String)]) -> Value {
    let mut object = Map::new();
    for (key, value) in fields {
        object.insert(key.clone(), Value::String(value.clone()));
    }
    Value::Object(object)
}

/// Builds Alipay async-notify signing fields from either a JSON payload or an existing form body.
///
/// A JSON object is flattened into `key=value` fields (nested objects use dot-prefixed keys;
/// arrays and nulls are skipped). An existing form body is used as-is minus its `sign` field.
/// `sign_type` defaults to `RSA2`, `app_id` is filled when provided, and a missing `notify_id`
/// is synthesized from `timestamp` so the payload remains a valid notify.
///
/// # Errors
///
/// Returns a message when the body is not a JSON object or contains a malformed form field.
pub fn notify_sign_fields(
    body: &str,
    app_id: Option<&str>,
    timestamp: i64,
) -> Result<BTreeMap<String, String>, String> {
    let trimmed = body.trim();
    let mut fields = BTreeMap::new();
    if trimmed.starts_with('{') {
        let payload: Value = serde_json::from_str(trimmed)
            .map_err(|error| format!("notification payload is not valid JSON: {error}"))?;
        if !payload.is_object() {
            return Err("notification payload must be a JSON object".to_string());
        }
        flatten_notify_json_fields("", &payload, &mut fields);
    } else {
        for pair in trimmed.split('&').filter(|pair| !pair.is_empty()) {
            let Some((key, value)) = pair.split_once('=') else {
                return Err("notification form payload contains a malformed field".to_string());
            };
            if key == "sign" {
                continue;
            }
            fields.insert(key.to_owned(), value.to_owned());
        }
    }
    if !fields.contains_key("sign_type") {
        fields.insert("sign_type".to_owned(), "RSA2".to_owned());
    }
    if let Some(app_id) = app_id.map(str::trim).filter(|value| !value.is_empty()) {
        fields
            .entry("app_id".to_owned())
            .or_insert(app_id.to_owned());
    }
    fields
        .entry("notify_id".to_owned())
        .or_insert_with(|| format!("sdkwork-notify-{timestamp}"));
    Ok(fields)
}

fn flatten_notify_json_fields(prefix: &str, value: &Value, out: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                let next = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten_notify_json_fields(&next, value, out);
            }
        }
        Value::Null | Value::Array(_) => {}
        Value::String(text) => {
            out.insert(prefix.to_owned(), text.clone());
        }
        Value::Bool(boolean) => {
            out.insert(prefix.to_owned(), boolean.to_string());
        }
        Value::Number(number) => {
            out.insert(prefix.to_owned(), number.to_string());
        }
    }
}
/// Extracts the Alipay cashier form and its action URL from gateway HTML.
///
/// Returns `None` when the text does not contain a form element.
#[must_use]
pub fn extract_pay_form(text: &str) -> Option<(String, String)> {
    let lower = text.to_ascii_lowercase();
    let form_start = lower.find("<form")?;
    let form_end = lower[form_start..].find("</form>")? + form_start + "</form>".len();
    let action_start = lower[form_start..].find("action=")? + form_start + "action=".len();
    let action_bytes = text.as_bytes();
    let url = match action_bytes.get(action_start).copied() {
        Some(b'"') | Some(b'\'') => {
            let quote = action_bytes[action_start] as char;
            let url_start = action_start + 1;
            let relative = text[url_start..].find(quote)?;
            text[url_start..url_start + relative].to_owned()
        }
        _ => {
            let rest = &text[action_start..];
            let end = rest
                .find(|character: char| character.is_whitespace() || character == '>')
                .unwrap_or(rest.len());
            text[action_start..action_start + end].to_owned()
        }
    };
    Some((
        text[form_start..form_end].to_owned(),
        decode_html_entities(&url),
    ))
}

/// Decodes the HTML entities that commonly appear inside gateway URLs.
#[must_use]
pub fn decode_html_entities(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

/// Normalizes the gateway body of a redirect-style Alipay product.
///
/// `page.pay`/`wap.pay` answer with an auto-submit form HTML document or a bare
/// URL; `app.pay` answers with the RSA2-signed `orderStr`. Synchronous responses
/// carry no trade id, so the merchant order number keeps the attempt reference
/// stable for later provider queries.
#[must_use]
pub fn normalize_redirect_response(method_key: &str, out_trade_no: &str, text: &str) -> Value {
    let mut normalized = Map::new();
    if method_key == "alipay_app" {
        if !text.trim().is_empty() {
            normalized.insert("orderStr".to_owned(), json!(text));
        }
    } else if let Some((form, action)) = extract_pay_form(text) {
        normalized.insert("payForm".to_owned(), json!(form));
        normalized.insert("redirect_url".to_owned(), json!(action));
    } else if !text.trim().is_empty() {
        normalized.insert("redirect_url".to_owned(), json!(text));
    }
    normalized.insert("out_trade_no".to_owned(), json!(out_trade_no));
    Value::Object(normalized)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::*;
    use serde_json::json;

    #[test]
    fn maps_product_keys_to_openapi_methods() {
        assert_eq!(
            method_for_key("alipay"),
            (METHOD_TRADE_PRECREATE, Some("qr_code"))
        );
        assert_eq!(method_for_key("alipay_pc"), (METHOD_TRADE_PAGE_PAY, None));
        assert_eq!(method_for_key("alipay_wap"), (METHOD_TRADE_WAP_PAY, None));
        assert_eq!(method_for_key("alipay_app"), (METHOD_TRADE_APP_PAY, None));
        assert_eq!(method_for_key("alipay_jsapi"), (METHOD_TRADE_CREATE, None));
        assert_eq!(
            method_for_key("unknown"),
            (METHOD_TRADE_PRECREATE, Some("qr_code"))
        );
    }

    #[test]
    fn unwraps_envelopes_and_reports_vendor_errors() {
        let payload = json!({
            "alipay_trade_precreate_response": {
                "code": "10000",
                "out_trade_no": "OT-1",
                "qr_code": "https://qr.alipay.com/x"
            }
        });
        let response =
            unwrap_response_payload(METHOD_TRADE_PRECREATE, payload).expect("successful envelope");
        assert_eq!(response["out_trade_no"], json!("OT-1"));

        let failed = unwrap_response_payload(
            METHOD_TRADE_PRECREATE,
            json!({
                "alipay_trade_precreate_response": {
                    "code": "40004",
                    "sub_code": "ACQ.TRADE_HAS_SUCCESS",
                    "sub_msg": "trade already paid"
                }
            }),
        )
        .expect_err("vendor failure");
        assert_eq!(failed.method(), METHOD_TRADE_PRECREATE);
        assert_eq!(failed.response_code(), "40004/ACQ.TRADE_HAS_SUCCESS");
        assert!(failed.to_string().contains("trade already paid"));
    }

    #[test]
    fn builds_trade_biz_content_for_each_product() {
        let base = |method_key| AlipayTradeBizContent {
            method_key,
            out_trade_no: "OT-1",
            total_amount: "12.34",
            subject: "Order",
            tenant_id: Some("100001"),
            notify_url: Some("https://example.com/notify"),
            return_url: Some("https://example.com/return"),
            buyer_id: Some("buyer-1"),
            timeout_express: Some("15m"),
        };
        let qr = build_trade_biz_content(&base("alipay_qr")).expect("qr biz");
        assert_eq!(qr["out_trade_no"], json!("OT-1"));
        assert_eq!(qr["total_amount"], json!("12.34"));
        assert_eq!(qr["passback_params"], json!("tenant_id=100001"));
        assert_eq!(qr["notify_url"], json!("https://example.com/notify"));
        assert_eq!(qr["timeout_express"], json!("15m"));
        assert!(qr.get("product_code").is_none());

        let pc = build_trade_biz_content(&base("alipay_pc")).expect("pc biz");
        assert_eq!(pc["product_code"], json!(PRODUCT_FAST_INSTANT_TRADE_PAY));
        assert_eq!(pc["return_url"], json!("https://example.com/return"));
        let wap = build_trade_biz_content(&base("alipay_wap")).expect("wap biz");
        assert_eq!(wap["product_code"], json!(PRODUCT_QUICK_WAP_WAY));
        let jsapi = build_trade_biz_content(&base("alipay_jsapi")).expect("jsapi biz");
        assert_eq!(jsapi["buyer_id"], json!("buyer-1"));

        let mut missing_buyer = base("alipay_jsapi");
        missing_buyer.buyer_id = None;
        assert!(build_trade_biz_content(&missing_buyer).is_err());
        assert!(build_trade_biz_content(&base("unknown")).is_err());
    }

    #[test]
    fn formats_timeout_express_against_the_supplied_clock() {
        let now = DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
            .expect("now")
            .with_timezone(&Utc);
        assert_eq!(
            timeout_express_until(Some("2027-01-01T00:15:30Z"), now),
            Ok(Some("15m".to_string()))
        );
        assert_eq!(timeout_express_until(None, now), Ok(None));
        assert!(timeout_express_until(Some("2026-12-31T23:59:00Z"), now).is_err());
        assert!(timeout_express_until(Some("2027-01-01T00:00:30Z"), now).is_err());
        assert!(timeout_express_until(Some("not-a-time"), now).is_err());
    }

    #[test]
    fn parses_operation_responses_with_status_fallbacks() {
        let response = json!({
            "trade_no": "2027010122001",
            "trade_status": "TRADE_SUCCESS",
            "msg": "Success"
        });
        let parsed = parse_operation_response(&response, true).expect("parsed");
        assert_eq!(parsed.native_id, "2027010122001");
        assert_eq!(parsed.raw_status.as_deref(), Some("TRADE_SUCCESS"));

        let msg_only =
            parse_operation_response(&json!({"out_trade_no": "OT-1", "msg": "OK"}), true)
                .expect("parsed msg fallback");
        assert_eq!(msg_only.raw_status.as_deref(), Some("OK"));
        let refund_query =
            parse_operation_response(&json!({"notify_id": "N-1", "msg": "OK"}), false)
                .expect("parsed refund query");
        assert!(refund_query.raw_status.is_none());
        assert!(parse_operation_response(&json!({}), true).is_err());
    }

    #[test]
    fn parses_percent_encoded_form_fields() {
        let fields =
            parse_form_fields(b"b=two+words&a=one&sign=ignored&empty=&enc=%E4%B8%AD%E6%96%87")
                .expect("form fields");
        assert_eq!(form_field_value(&fields, "b").as_deref(), Some("two words"));
        assert_eq!(form_field_value(&fields, "enc").as_deref(), Some("中文"));
        assert_eq!(form_field_value(&fields, "missing"), None);
        assert_eq!(percent_decode_component("%ZZ"), Ok("%ZZ".to_string()));
        assert!(parse_form_fields(&[0xff, 0xfe]).is_err());
    }

    #[test]
    fn canonicalizes_and_converts_notify_forms() {
        let fields = [
            ("trade_status".to_string(), "TRADE_SUCCESS".to_string()),
            ("sign".to_string(), "signature".to_string()),
            ("sign_type".to_string(), "RSA2".to_string()),
            ("out_trade_no".to_string(), "OT-1".to_string()),
            ("empty".to_string(), String::new()),
        ];
        assert_eq!(
            canonical_form_payload(&fields),
            "out_trade_no=OT-1&trade_status=TRADE_SUCCESS"
        );
        assert_eq!(
            form_field_value(&fields, "trade_status").as_deref(),
            Some("TRADE_SUCCESS")
        );
        let json = form_fields_to_json(&fields);
        assert_eq!(json["out_trade_no"], json!("OT-1"));
        assert_eq!(json["sign"], json!("signature"));
    }

    #[test]
    fn extracts_pay_forms_and_normalizes_redirect_responses() {
        let html = "<form id='p' name='p' action='https://openapi.alipay.com/gateway.do?a=1&amp;b=2' method='post'><input name='biz_content' value='{}'></form>";
        let (form, action) = extract_pay_form(html).expect("pay form");
        assert!(form.starts_with("<form"));
        assert!(form.ends_with("</form>"));
        assert_eq!(action, "https://openapi.alipay.com/gateway.do?a=1&b=2");
        assert!(extract_pay_form("<html></html>").is_none());
        assert_eq!(decode_html_entities("a&amp;b&quot;c&#39;d"), "a&b\"c'd");

        let app = normalize_redirect_response("alipay_app", "OT-APP", "orderStr-value");
        assert_eq!(app["orderStr"], json!("orderStr-value"));
        assert_eq!(app["out_trade_no"], json!("OT-APP"));
        let pc = normalize_redirect_response("alipay_pc", "OT-PC", html);
        assert!(pc.get("payForm").is_some());
        assert!(pc.get("redirect_url").is_some());
        let bare =
            normalize_redirect_response("alipay_wap", "OT-WAP", "https://cashier.alipay.com/pay");
        assert_eq!(
            bare["redirect_url"],
            json!("https://cashier.alipay.com/pay")
        );
    }

    #[test]
    fn builds_notify_sign_fields_from_json_and_forms() {
        let json_fields = notify_sign_fields(
            r#"{"out_trade_no":"T-1","total_amount":"9.90","buyer_logon_id":"b***@example.com"}"#,
            Some("2021000000000000"),
            1700000000,
        );
        assert!(json_fields.is_ok());
        if let Ok(fields) = json_fields {
            assert_eq!(fields.get("out_trade_no").map(String::as_str), Some("T-1"));
            assert_eq!(fields.get("total_amount").map(String::as_str), Some("9.90"));
            assert_eq!(fields.get("sign_type").map(String::as_str), Some("RSA2"));
            assert_eq!(
                fields.get("app_id").map(String::as_str),
                Some("2021000000000000")
            );
            assert_eq!(
                fields.get("notify_id").map(String::as_str),
                Some("sdkwork-notify-1700000000")
            );
        }

        let form_fields = notify_sign_fields(
            "out_trade_no=T-2&total_amount=5.00&sign=OLD&app_id=APP",
            Some("IGNORED"),
            1700000001,
        );
        assert!(form_fields.is_ok());
        if let Ok(fields) = form_fields {
            assert_eq!(fields.get("out_trade_no").map(String::as_str), Some("T-2"));
            assert_eq!(fields.get("app_id").map(String::as_str), Some("APP"));
            assert!(!fields.contains_key("sign"));
            assert_eq!(
                fields.get("notify_id").map(String::as_str),
                Some("sdkwork-notify-1700000001")
            );
        }
        assert!(notify_sign_fields("[1,2]", None, 1).is_err());
        assert!(notify_sign_fields("broken-field", None, 1).is_err());
    }
}

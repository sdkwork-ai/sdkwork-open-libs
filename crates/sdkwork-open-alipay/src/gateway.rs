//! Alipay open-gateway response envelopes, notify forms, and redirect products.

use std::fmt;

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
}

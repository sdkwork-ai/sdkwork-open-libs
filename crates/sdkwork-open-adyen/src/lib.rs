//! Adyen Checkout API endpoint metadata and webhook verification.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, Mac as _};
use serde_json::{Value, json};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Adyen test Checkout API origin.
pub const ADYEN_CHECKOUT_TEST_ORIGIN: &str = "https://checkout-test.adyen.com";
/// Adyen live Checkout API origin.
pub const ADYEN_CHECKOUT_LIVE_ORIGIN: &str = "https://checkout-live.adyen.com";
/// Adyen Checkout API version segment.
pub const ADYEN_CHECKOUT_API_VERSION: &str = "v71";
/// Adyen Checkout API key header.
pub const ADYEN_API_KEY_HEADER: &str = "x-API-Key";
/// Adyen request idempotency header.
pub const ADYEN_IDEMPOTENCY_KEY_HEADER: &str = "Idempotency-Key";

/// Builds the versioned Adyen Checkout API base URL.
#[must_use]
pub fn checkout_base_url(sandbox: bool) -> String {
    let origin = if sandbox {
        ADYEN_CHECKOUT_TEST_ORIGIN
    } else {
        ADYEN_CHECKOUT_LIVE_ORIGIN
    };
    format!("{origin}/{ADYEN_CHECKOUT_API_VERSION}")
}

/// Path of the Checkout payments endpoint.
#[must_use]
pub fn payments_path() -> &'static str {
    "/payments"
}

/// Path of the cancellation endpoint for one payment reference.
#[must_use]
pub fn cancel_path(payment_reference: &str) -> String {
    format!("/payments/{payment_reference}/cancels")
}

/// Path of the refund endpoint for one payment reference.
#[must_use]
pub fn refund_path(payment_reference: &str) -> String {
    format!("/payments/{payment_reference}/refunds")
}

/// Builds the Adyen API-key and optional idempotency headers.
#[must_use]
pub fn api_key_headers(api_key: &str, idempotency_key: Option<&str>) -> Vec<(String, String)> {
    let mut headers = vec![(ADYEN_API_KEY_HEADER.to_string(), api_key.trim().to_string())];
    if let Some(idempotency_key) = idempotency_key {
        headers.push((
            ADYEN_IDEMPOTENCY_KEY_HEADER.to_string(),
            idempotency_key.to_string(),
        ));
    }
    headers
}

fn hmac_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace(':', "\\:")
}

/// Builds the canonical Adyen standard-webhook signing string.
#[must_use]
pub fn hmac_signing_string(item: &Value) -> Option<String> {
    let psp_reference = item.get("pspReference").and_then(Value::as_str)?;
    let original_reference = item
        .get("originalReference")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let merchant_account_code = item.get("merchantAccountCode").and_then(Value::as_str)?;
    let merchant_reference = item.get("merchantReference").and_then(Value::as_str)?;
    let amount_value = item
        .pointer("/amount/value")
        .and_then(Value::as_i64)?
        .to_string();
    let amount_currency = item.pointer("/amount/currency").and_then(Value::as_str)?;
    let event_code = item.get("eventCode").and_then(Value::as_str)?;
    let success = item.get("success").and_then(Value::as_str)?;
    let fields = [
        psp_reference,
        original_reference,
        merchant_account_code,
        merchant_reference,
        amount_value.as_str(),
        amount_currency,
        event_code,
        success,
    ];
    Some(
        fields
            .iter()
            .map(|field| hmac_escape(field))
            .collect::<Vec<_>>()
            .join(":"),
    )
}

/// Computes the base64 HMAC-SHA256 webhook signature for one notification item.
#[must_use]
pub fn hmac_signature(hmac_key_hex: &str, item: &Value) -> Option<String> {
    let payload = hmac_signing_string(item)?;
    let key_hex = hmac_key_hex.trim();
    if key_hex.is_empty() {
        return None;
    }
    let key = hex::decode(key_hex).ok()?;
    let mut mac = HmacSha256::new_from_slice(&key).ok()?;
    mac.update(payload.as_bytes());
    Some(STANDARD.encode(mac.finalize().into_bytes()))
}

/// Verifies the `additionalData.hmacSignature` of one Adyen webhook item.
#[must_use]
pub fn verify_webhook_hmac(hmac_key_hex: &str, item: &Value) -> bool {
    let Some(provided) = item
        .pointer("/additionalData/hmacSignature")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    let Some(expected) = hmac_signature(hmac_key_hex, item) else {
        return false;
    };
    provided == expected
}

/// Normalized fields from an Adyen Checkout operation response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdyenOperationResponse {
    /// Adyen payment reference (`pspReference`) when reported.
    pub psp_reference: Option<String>,
    /// Vendor result/status (`resultCode` or `status`) when reported.
    pub raw_status: Option<String>,
    /// Redirect URL (`action.url`) for redirect-based payment methods.
    pub redirect_url: Option<String>,
}

/// Extracts normalized fields from an Adyen Checkout operation response.
///
/// # Errors
///
/// Returns an error message when the payload is not a JSON object.
pub fn parse_operation_response(
    response: &Value,
) -> std::result::Result<AdyenOperationResponse, String> {
    if !response.is_object() {
        return Err("Adyen response is not a JSON object".to_string());
    }
    let psp_reference = response
        .get("pspReference")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let raw_status = response
        .get("resultCode")
        .or_else(|| response.get("status"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let redirect_url = response
        .pointer("/action/url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    Ok(AdyenOperationResponse {
        psp_reference,
        raw_status,
        redirect_url,
    })
}

/// Maps an Adyen product key to its server-built paymentMethod object.
///
/// Returns `None` when the product requires the client-side
/// `payment_method_payload` object instead.
#[must_use]
pub fn payment_method_for_scene(scene: &str) -> Option<Value> {
    match scene.trim().to_ascii_lowercase().as_str() {
        "adyen_ideal" => Some(json!({ "type": "ideal" })),
        _ => None,
    }
}

/// Extracts the standard-webhook notification items from an Adyen payload.
#[must_use]
pub fn webhook_items(payload: &Value) -> Vec<&Value> {
    payload
        .get("notificationItems")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|entry| entry.get("NotificationRequestItem"))
                .filter(|item| item.is_object())
                .collect()
        })
        .unwrap_or_default()
}

/// Builds the stable Adyen webhook event id from one notification item.
#[must_use]
pub fn event_id(item: &Value) -> Option<String> {
    let psp_reference = item
        .get("pspReference")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let event_code = item
        .get("eventCode")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    Some(match event_code {
        Some(event_code) => format!("{event_code}:{psp_reference}"),
        None => psp_reference.to_owned(),
    })
}

/// Maps an Adyen standard-webhook event to the normalized provider status.
#[must_use]
pub fn webhook_status(event_code: &str, success: bool) -> Option<&'static str> {
    let status = match event_code.trim().to_ascii_uppercase().as_str() {
        "AUTHORISATION" => {
            if success {
                "authorised"
            } else {
                "refused"
            }
        }
        "CAPTURE" => {
            if success {
                "captured"
            } else {
                "capture_failed"
            }
        }
        "CAPTURE_FAILED" => "capture_failed",
        "CANCELLATION" => {
            if success {
                "cancelled"
            } else {
                "cancellation_failed"
            }
        }
        "CANCELLATION_FAILED" => "cancellation_failed",
        "REFUND" => {
            if success {
                "refund_succeeded"
            } else {
                "refund_failed"
            }
        }
        "REFUND_FAILED" => "refund_failed",
        _ => return None,
    };
    Some(status)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use serde_json::json;

    fn item() -> Value {
        json!({
            "pspReference": "8836123456789012",
            "originalReference": "8812345678901234",
            "merchantAccountCode": "TestMerchant",
            "merchantReference": "order:1001",
            "amount": { "value": 1250, "currency": "EUR" },
            "eventCode": "AUTHORISATION",
            "success": "true",
            "additionalData": { "hmacSignature": "" }
        })
    }

    #[test]
    fn builds_checkout_urls_paths_and_headers() {
        assert_eq!(
            checkout_base_url(true),
            "https://checkout-test.adyen.com/v71"
        );
        assert_eq!(
            checkout_base_url(false),
            "https://checkout-live.adyen.com/v71"
        );
        assert_eq!(payments_path(), "/payments");
        assert_eq!(cancel_path("pay_1"), "/payments/pay_1/cancels");
        assert_eq!(refund_path("pay_1"), "/payments/pay_1/refunds");
        let headers = api_key_headers(" secret ", Some("idem-1"));
        assert_eq!(headers[0].0, ADYEN_API_KEY_HEADER);
        assert_eq!(headers[0].1, "secret");
        assert_eq!(headers[1].0, ADYEN_IDEMPOTENCY_KEY_HEADER);
    }

    #[test]
    fn parses_operation_responses_and_redirects() -> std::result::Result<(), String> {
        let parsed = parse_operation_response(&json!({
            "pspReference": "psp_1",
            "resultCode": "Authorised",
            "action": {"url": "https://test.adyen.com/hpp/redirect"}
        }))?;
        assert_eq!(parsed.psp_reference.as_deref(), Some("psp_1"));
        assert_eq!(parsed.raw_status.as_deref(), Some("Authorised"));
        assert_eq!(
            parsed.redirect_url.as_deref(),
            Some("https://test.adyen.com/hpp/redirect")
        );
        assert!(parse_operation_response(&json!([])).is_err());

        let status =
            parse_operation_response(&json!({"pspReference": "psp_2", "status": "received"}))?;
        assert_eq!(status.raw_status.as_deref(), Some("received"));
        Ok(())
    }

    #[test]
    fn maps_payment_methods_webhook_items_and_statuses() {
        assert_eq!(
            payment_method_for_scene(" Adyen_Ideal "),
            Some(json!({"type": "ideal"}))
        );
        assert_eq!(payment_method_for_scene("adyen_card"), None);

        let payload = json!({
            "notificationItems": [
                {"NotificationRequestItem": {"pspReference": "psp_1", "eventCode": "AUTHORISATION", "success": "true"}},
                {"Other": true}
            ]
        });
        let items = webhook_items(&payload);
        assert_eq!(items.len(), 1);
        assert_eq!(event_id(items[0]).as_deref(), Some("AUTHORISATION:psp_1"));
        assert_eq!(webhook_status("AUTHORISATION", true), Some("authorised"));
        assert_eq!(webhook_status("CAPTURE", false), Some("capture_failed"));
        assert_eq!(webhook_status("REFUND", false), Some("refund_failed"));
        assert_eq!(webhook_status("ORDER_CLOSED", true), None);
    }

    #[test]
    fn signing_string_escapes_and_verifies_hmac() {
        let mut signed = item();
        let payload = hmac_signing_string(&signed).expect("signing string");
        assert!(payload.contains("order\\:1001"));
        let key_hex = "00112233445566778899aabbccddeeff";
        assert!(!verify_webhook_hmac(key_hex, &signed));
        let signature = hmac_signature(key_hex, &signed).expect("signature");
        signed["additionalData"]["hmacSignature"] = json!(signature);
        assert!(verify_webhook_hmac(key_hex, &signed));
        let mut tampered = signed.clone();
        tampered["amount"]["value"] = json!(9999);
        assert!(!verify_webhook_hmac(key_hex, &tampered));
        assert!(!verify_webhook_hmac(
            "ffffffffffffffffffffffffffffffff",
            &signed
        ));
        assert!(!verify_webhook_hmac("not-a-hex-key", &signed));
    }
}

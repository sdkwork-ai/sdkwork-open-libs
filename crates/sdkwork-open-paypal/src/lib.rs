//! PayPal Orders API client.

#![warn(missing_docs)]

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde_json::Value;
use url::form_urlencoded;

/// PayPal live API base URL.
pub const PAYPAL_API_BASE: &str = "https://api-m.paypal.com";
/// PayPal sandbox API base URL.
pub const PAYPAL_SANDBOX_API_BASE: &str = "https://api-m.sandbox.paypal.com";
const TOKEN_REFRESH_SKEW_SECONDS: u64 = 60;

#[derive(Clone)]
struct CachedToken {
    access_token: String,
    expires_at: Instant,
}

/// PayPal API client.
#[derive(Clone)]
pub struct PayPalClient {
    client_id: String,
    client_secret: String,
    transport: Arc<dyn HttpTransport>,
    base_url: String,
    token: Arc<Mutex<Option<CachedToken>>>,
}

impl fmt::Debug for PayPalClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PayPalClient")
            .field("base_url", &self.base_url)
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl PayPalClient {
    /// Creates a live PayPal client.
    #[must_use]
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            transport,
            base_url: PAYPAL_API_BASE.to_string(),
            token: Arc::new(Mutex::new(None)),
        }
    }
    /// Creates a client with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns a transport configuration error.
    pub fn with_reqwest(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Result<Self> {
        let transport: Arc<dyn HttpTransport> = Arc::new(
            sdkwork_open_core::transport::ReqwestTransport::new(Duration::from_secs(15))?,
        );
        Ok(Self::new(client_id, client_secret, transport))
    }
    /// Switches the client to the PayPal sandbox.
    #[must_use]
    pub fn sandbox(mut self) -> Self {
        self.base_url = PAYPAL_SANDBOX_API_BASE.to_string();
        self
    }
    /// Replaces the API base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }
    fn cached_token(&self) -> Option<String> {
        let guard = self.token.lock().ok()?;
        let cached = guard.as_ref()?;
        if cached.expires_at > Instant::now() {
            Some(cached.access_token.clone())
        } else {
            None
        }
    }
    async fn access_token(&self) -> Result<String> {
        if let Some(token) = self.cached_token() {
            return Ok(token);
        }
        let credentials = base64::engine::general_purpose::STANDARD
            .encode(format!("{}:{}", self.client_id, self.client_secret));
        let form = form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "client_credentials")
            .finish();
        let request = HttpRequest::new(
            HttpMethod::Post,
            format!("{}/v1/oauth2/token", self.base_url),
        )
        .header("Authorization", format!("Basic {credentials}"))
        .header("Accept", "application/json")
        .raw_body(form.into_bytes(), "application/x-www-form-urlencoded");
        let response = self.send_with_retry(request, true).await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "PAYPAL_TOKEN_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let value: Value = serde_json::from_str(&text).map_err(Error::from)?;
        let access_token = value
            .get("access_token")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| {
                Error::InvalidResponse("PayPal token response is missing access_token".to_string())
            })?;
        let expires_in = value
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(TOKEN_REFRESH_SKEW_SECONDS * 2);
        let ttl = expires_in
            .clamp(TOKEN_REFRESH_SKEW_SECONDS * 2, 3600)
            .saturating_sub(TOKEN_REFRESH_SKEW_SECONDS);
        if let Ok(mut guard) = self.token.lock() {
            *guard = Some(CachedToken {
                access_token: access_token.clone(),
                expires_at: Instant::now() + Duration::from_secs(ttl),
            });
        }
        Ok(access_token)
    }
    async fn send_with_retry(
        &self,
        request: HttpRequest,
        retryable: bool,
    ) -> Result<sdkwork_open_core::HttpResponse> {
        let mut last_error: Option<String> = None;
        for attempt in 0..3_u32 {
            match self.transport.send(request.clone()).await {
                Ok(response) if (200..300).contains(&response.status) => return Ok(response),
                Ok(response) => {
                    if retryable
                        && matches!(response.status, 429 | 500 | 502 | 503 | 504)
                        && attempt < 2
                    {
                        last_error = Some(format!("HTTP status {}", response.status));
                        tokio::time::sleep(Duration::from_millis(200 * u64::from(attempt + 1)))
                            .await;
                        continue;
                    }
                    return Ok(response);
                }
                Err(error) => {
                    last_error = Some(error.to_string());
                    if retryable && attempt < 2 {
                        tokio::time::sleep(Duration::from_millis(200 * u64::from(attempt + 1)))
                            .await;
                        continue;
                    }
                    return Err(error);
                }
            }
        }
        Err(Error::Transport(
            last_error.unwrap_or_else(|| "PayPal request failed".to_string()),
        ))
    }
    /// Sends a signed-in JSON request to a PayPal path.
    ///
    /// # Errors
    ///
    /// Returns transport, input, or provider errors.
    pub async fn send_json(
        &self,
        method: &str,
        path: &str,
        payload: Option<Value>,
        request_id: Option<&str>,
    ) -> Result<Value> {
        let token = self.access_token().await?;
        let body = match payload {
            Some(payload) => serde_json::to_vec(&payload)?,
            None => Vec::new(),
        };
        let http_method = match method.to_ascii_uppercase().as_str() {
            "GET" => HttpMethod::Get,
            "PUT" => HttpMethod::Put,
            "DELETE" => HttpMethod::Delete,
            _ => HttpMethod::Post,
        };
        let mut request = HttpRequest::new(http_method, format!("{}{}", self.base_url, path))
            .header("Authorization", format!("Bearer {token}"))
            .header("Accept", "application/json");
        if !body.is_empty() {
            request = request.json_body(&serde_json::from_slice::<Value>(&body)?)?;
        }
        if let Some(request_id) = request_id {
            request = request.header("PayPal-Request-Id", request_id);
        }
        let retryable = method.eq_ignore_ascii_case("GET") || request_id.is_some();
        let response = self.send_with_retry(request, retryable).await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "PAYPAL_HTTP_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(Error::from)
    }
    /// Creates an order with a decimal amount string.
    ///
    /// # Errors
    ///
    /// Returns transport, input, or provider errors.
    pub async fn create_order(
        &self,
        amount: &str,
        currency: &str,
        reference_id: Option<&str>,
    ) -> Result<Value> {
        let payload = serde_json::json!({ "intent": "CAPTURE", "purchase_units": [{ "amount": { "currency_code": currency, "value": amount }, "reference_id": reference_id }] });
        self.send_json("POST", "/v2/checkout/orders", Some(payload), None)
            .await
    }
    /// Verifies a PayPal webhook using the remote verify-webhook-signature API.
    ///
    /// Returns `(verified, event_id)` for the provider verification result.
    ///
    /// # Errors
    ///
    /// Returns invalid JSON, transport, or provider errors.
    pub async fn verify_webhook_signature(
        &self,
        webhook_id: &str,
        headers: &[(String, String)],
        body: &[u8],
    ) -> Result<(bool, Option<String>)> {
        let event: Value = serde_json::from_slice(body).map_err(|error| {
            Error::InvalidResponse(format!("PayPal webhook JSON is invalid: {error}"))
        })?;
        let transmission = |name: &str| {
            headers
                .iter()
                .find(|(header, _)| header.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        };
        let Some(auth_algo) = transmission("paypal-auth-algo") else {
            return Ok((false, None));
        };
        let Some(cert_url) = transmission("paypal-cert-url") else {
            return Ok((false, None));
        };
        let Some(transmission_id) = transmission("paypal-transmission-id") else {
            return Ok((false, None));
        };
        let Some(transmission_sig) = transmission("paypal-transmission-sig") else {
            return Ok((false, None));
        };
        let Some(transmission_time) = transmission("paypal-transmission-time") else {
            return Ok((false, None));
        };
        let payload = serde_json::json!({
            "auth_algo": auth_algo, "cert_url": cert_url, "transmission_id": transmission_id, "transmission_sig": transmission_sig,
            "transmission_time": transmission_time, "webhook_id": webhook_id, "webhook_event": event
        });
        let response = self
            .send_json(
                "POST",
                "/v1/notifications/verify-webhook-signature",
                Some(payload),
                None,
            )
            .await?;
        let verified =
            response.get("verification_status").and_then(Value::as_str) == Some("SUCCESS");
        Ok((
            verified,
            if verified {
                event.get("id").and_then(Value::as_str).map(str::to_string)
            } else {
                None
            },
        ))
    }
}

/// Normalized PayPal order or refund response fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayPalOperationResponse {
    /// PayPal resource id (`id`).
    pub native_id: String,
    /// PayPal resource status (`status`) when reported.
    pub raw_status: Option<String>,
    /// PayPal approval link (`links[rel=approve].href`) when reported.
    pub approve_url: Option<String>,
}

fn parse_operation_response(
    response: &Value,
    missing_id_message: &str,
    include_approve_url: bool,
) -> std::result::Result<PayPalOperationResponse, String> {
    let native_id = response
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| missing_id_message.to_string())?;
    let approve_url = if include_approve_url {
        response
            .get("links")
            .and_then(Value::as_array)
            .and_then(|links| {
                links
                    .iter()
                    .find(|link| link.get("rel").and_then(Value::as_str) == Some("approve"))
                    .and_then(|link| link.get("href"))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
    } else {
        None
    };
    Ok(PayPalOperationResponse {
        native_id,
        raw_status: response
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_owned),
        approve_url,
    })
}

/// Parses a PayPal order response.
///
/// # Errors
///
/// Returns an error message when the response has no string `id`.
pub fn parse_order_response(
    response: &Value,
) -> std::result::Result<PayPalOperationResponse, String> {
    parse_operation_response(response, "PayPal order response is missing id", true)
}

/// Parses a PayPal refund response.
///
/// # Errors
///
/// Returns an error message when the response has no string `id`.
pub fn parse_refund_response(
    response: &Value,
) -> std::result::Result<PayPalOperationResponse, String> {
    parse_operation_response(response, "PayPal refund response is missing id", false)
}

/// Extracts the first capture resource with an id from a PayPal order.
#[must_use]
pub fn capture_resource(order: &Value) -> Option<&Value> {
    order
        .pointer("/purchase_units/0/payments/captures/0")
        .filter(|capture| capture.get("id").and_then(Value::as_str).is_some())
}

/// Maps a PayPal webhook event type to the order/capture status vocabulary.
///
/// Refund events stay `None` on the payment: refund completeness is tracked
/// on refund rows by the refund webhook family, never on the attempt status.
#[must_use]
pub fn event_payment_status(event_type: &str) -> Option<&'static str> {
    match event_type.trim().to_ascii_uppercase().as_str() {
        "PAYMENT.CAPTURE.COMPLETED" | "CHECKOUT.ORDER.COMPLETED" => Some("COMPLETED"),
        "CHECKOUT.ORDER.APPROVED" => Some("APPROVED"),
        "PAYMENT.CAPTURE.PENDING" => Some("PENDING"),
        "PAYMENT.CAPTURE.DENIED" | "PAYMENT.CAPTURE.DECLINED" => Some("DECLINED"),
        "PAYMENT.CAPTURE.REVERSED" | "CHECKOUT.ORDER.VOIDED" => Some("VOIDED"),
        _ => None,
    }
}

/// Returns whether a value is a URL/path-safe PayPal resource id.
#[must_use]
pub fn is_valid_resource_id(value: &str) -> bool {
    !value.is_empty() && !value.contains('/') && !value.contains('?') && !value.contains('#')
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;

    #[test]
    fn parses_order_and_refund_responses() -> std::result::Result<(), String> {
        let order = parse_order_response(&serde_json::json!({
            "id": "5O190127TN364715T",
            "status": "CREATED",
            "links": [
                {"rel": "self", "href": "https://api-m.paypal.com/v2/checkout/orders/5O190127TN364715T"},
                {"rel": "approve", "href": "https://www.paypal.com/checkoutnow?token=5O190127TN364715T"}
            ]
        }))?;
        assert_eq!(order.native_id, "5O190127TN364715T");
        assert_eq!(order.raw_status.as_deref(), Some("CREATED"));
        assert_eq!(
            order.approve_url.as_deref(),
            Some("https://www.paypal.com/checkoutnow?token=5O190127TN364715T")
        );
        assert!(parse_order_response(&serde_json::json!({})).is_err());

        let refund = parse_refund_response(&serde_json::json!({
            "id": "REFUND-1",
            "status": "COMPLETED"
        }))?;
        assert_eq!(refund.native_id, "REFUND-1");
        assert_eq!(refund.raw_status.as_deref(), Some("COMPLETED"));
        assert!(refund.approve_url.is_none());
        assert!(parse_refund_response(&serde_json::json!({})).is_err());
        Ok(())
    }

    #[test]
    fn extracts_capture_resources_events_and_resource_ids() {
        let order = serde_json::json!({
            "purchase_units": [{
                "payments": {"captures": [{"id": "CAPTURE-1", "status": "COMPLETED"}]}
            }]
        });
        assert_eq!(
            capture_resource(&order)
                .and_then(|capture| capture.get("id"))
                .and_then(Value::as_str),
            Some("CAPTURE-1")
        );
        assert!(
            capture_resource(&serde_json::json!({
                "purchase_units": [{"payments": {"captures": [{}]}}]
            }))
            .is_none()
        );

        assert_eq!(
            event_payment_status("payment.capture.completed"),
            Some("COMPLETED")
        );
        assert_eq!(
            event_payment_status("PAYMENT.CAPTURE.DECLINED"),
            Some("DECLINED")
        );
        assert_eq!(event_payment_status("PAYMENT.CAPTURE.REFUNDED"), None);
        assert!(is_valid_resource_id("5O190127TN364715T"));
        assert!(!is_valid_resource_id(""));
        assert!(!is_valid_resource_id("orders/1"));
        assert!(!is_valid_resource_id("orders?x=1"));
    }

    #[tokio::test]
    async fn creates_an_order_with_bearer_token() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "access_token": "paypal-token", "expires_in": 3600 }))
            .expect("token");
        transport
            .push_json(&serde_json::json!({ "id": "order-1" }))
            .expect("order");
        let client = PayPalClient::new("client", "secret", transport.clone());
        let value = client
            .create_order("12.34", "USD", Some("ref-1"))
            .await
            .expect("order");
        assert_eq!(value["id"], "order-1");
        assert!(
            transport
                .last_request()
                .expect("request")
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer paypal-token")
        );
    }
}

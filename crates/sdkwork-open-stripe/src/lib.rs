//! Stripe payment API client.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde_json::Value;
use sha2::Sha256;
use url::form_urlencoded;

/// Stripe API base URL.
pub const STRIPE_API_BASE: &str = "https://api.stripe.com";
/// Allowed clock skew for Stripe webhook signatures.
pub const STRIPE_WEBHOOK_TOLERANCE_SECONDS: i64 = 300;

/// Stripe API client.
#[derive(Clone)]
pub struct StripeClient {
    secret_key: String,
    transport: Arc<dyn HttpTransport>,
    base_url: String,
}

impl fmt::Debug for StripeClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StripeClient")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl StripeClient {
    /// Creates a client with an injected transport.
    #[must_use]
    pub fn new(secret_key: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            secret_key: secret_key.into(),
            transport,
            base_url: STRIPE_API_BASE.to_string(),
        }
    }
    /// Creates a client with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns a transport configuration error.
    pub fn with_reqwest(secret_key: impl Into<String>) -> Result<Self> {
        let transport: Arc<dyn HttpTransport> = Arc::new(
            sdkwork_open_core::transport::ReqwestTransport::new(Duration::from_secs(15))?,
        );
        Ok(Self::new(secret_key, transport))
    }
    /// Replaces the API base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }
    fn request(&self, method: HttpMethod, path: &str) -> HttpRequest {
        HttpRequest::new(method, format!("{}{}", self.base_url, path))
            .header("Authorization", format!("Bearer {}", self.secret_key))
            .header("Accept", "application/json")
    }
    async fn send_with_retry(&self, request: HttpRequest, retryable: bool) -> Result<Value> {
        let mut last_error: Option<String> = None;
        for attempt in 0..3_u32 {
            match self.transport.send(request.clone()).await {
                Ok(response) if (200..300).contains(&response.status) => {
                    let text = response.text_lossy();
                    return serde_json::from_str(&text).map_err(Error::from);
                }
                Ok(response) => {
                    let status = response.status;
                    let body = response.text_lossy();
                    if retryable && matches!(status, 429 | 500 | 502 | 503 | 504) && attempt < 2 {
                        last_error = Some(format!(
                            "HTTP status {status}: {}",
                            body.chars().take(200).collect::<String>()
                        ));
                        tokio::time::sleep(Duration::from_millis(200 * u64::from(attempt + 1)))
                            .await;
                        continue;
                    }
                    return Err(Error::provider(
                        "STRIPE_HTTP_ERROR",
                        body.chars().take(300).collect::<String>(),
                        Some(status),
                    ));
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
            last_error.unwrap_or_else(|| "Stripe request failed".to_string()),
        ))
    }
    /// Sends a form POST to a Stripe path, retrying only when an idempotency key makes the call safe.
    ///
    /// # Errors
    ///
    /// Returns transport or provider errors.
    pub async fn post_form(
        &self,
        path: &str,
        form: Vec<(String, String)>,
        idempotency_key: Option<&str>,
    ) -> Result<Value> {
        let body = {
            let mut serializer = form.into_iter().fold(
                form_urlencoded::Serializer::new(String::new()),
                |mut serializer, (key, value)| {
                    serializer.append_pair(&key, &value);
                    serializer
                },
            );
            serializer.finish()
        };
        let mut request = self
            .request(HttpMethod::Post, path)
            .raw_body(body.into_bytes(), "application/x-www-form-urlencoded");
        if let Some(key) = idempotency_key {
            request = request.header("Idempotency-Key", key);
        }
        self.send_with_retry(request, idempotency_key.is_some())
            .await
    }
    /// Sends a GET to a Stripe path.
    ///
    /// # Errors
    ///
    /// Returns transport or provider errors.
    pub async fn get(&self, path: &str) -> Result<Value> {
        self.send_with_retry(self.request(HttpMethod::Get, path), true)
            .await
    }
    /// Creates a PaymentIntent with an integer minor-unit amount.
    ///
    /// # Errors
    ///
    /// Returns transport, input, or provider errors.
    pub async fn create_payment_intent(
        &self,
        amount_minor: i64,
        currency: &str,
        metadata: &[(String, String)],
    ) -> Result<Value> {
        if amount_minor <= 0 {
            return Err(Error::InvalidInput(
                "Stripe amount must be a positive minor-unit integer".to_string(),
            ));
        }
        let mut form = vec![
            ("amount".to_string(), amount_minor.to_string()),
            ("currency".to_string(), currency.to_ascii_lowercase()),
            (
                "automatic_payment_methods[enabled]".to_string(),
                "true".to_string(),
            ),
        ];
        for (key, value) in metadata {
            form.push((format!("metadata[{key}]"), value.clone()));
        }
        self.post_form("/v1/payment_intents", form, None).await
    }
    /// Retrieves a PaymentIntent.
    ///
    /// # Errors
    ///
    /// Returns transport or provider errors.
    pub async fn retrieve_payment_intent(&self, id: &str) -> Result<Value> {
        self.get(&format!("/v1/payment_intents/{id}")).await
    }
    /// Verifies a Stripe webhook signature at the current time.
    #[must_use]
    pub fn verify_webhook_signature(
        &self,
        webhook_secret: &str,
        signature_header: &str,
        body: &[u8],
    ) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|duration| i64::try_from(duration.as_secs()).ok());
        let Some(now) = now else {
            return false;
        };
        verify_webhook_signature_at(
            webhook_secret,
            signature_header,
            body,
            now,
            STRIPE_WEBHOOK_TOLERANCE_SECONDS,
        )
    }
    /// Parses the event id from a Stripe webhook body.
    ///
    /// # Errors
    ///
    /// Returns an error when the body is not valid JSON.
    pub fn webhook_event_id(&self, body: &[u8]) -> Result<Option<String>> {
        webhook_event_id(body)
    }
}

/// Verifies a Stripe webhook signature at an explicit time and tolerance.
#[must_use]
pub fn verify_webhook_signature_at(
    webhook_secret: &str,
    signature_header: &str,
    body: &[u8],
    now: i64,
    tolerance_seconds: i64,
) -> bool {
    let Some(timestamp) = signature_value(signature_header, "t") else {
        return false;
    };
    let Ok(timestamp) = timestamp.parse::<i64>() else {
        return false;
    };
    if tolerance_seconds < 0 || now.abs_diff(timestamp) > tolerance_seconds as u64 {
        return false;
    }
    let signatures = signature_values(signature_header, "v1");
    if signatures.is_empty() {
        return false;
    }
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(webhook_secret.as_bytes()) else {
        return false;
    };
    mac.update(format!("{timestamp}.").as_bytes());
    mac.update(body);
    let expected = hex::encode(mac.finalize().into_bytes());
    signatures
        .iter()
        .any(|signature| constant_time_eq(expected.as_bytes(), signature.as_bytes()))
}

/// Builds the Stripe-Signature header for a webhook body and timestamp.
#[must_use]
pub fn sign_webhook(webhook_secret: &str, body: &str, timestamp: i64) -> String {
    let mut mac = match Hmac::<Sha256>::new_from_slice(webhook_secret.as_bytes()) {
        Ok(mac) => mac,
        Err(_) => return format!("t={timestamp},v1="),
    };
    mac.update(format!("{timestamp}.").as_bytes());
    mac.update(body.as_bytes());
    format!(
        "t={timestamp},v1={}",
        hex::encode(mac.finalize().into_bytes())
    )
}

/// Parses the event id from a Stripe webhook body.
///
/// # Errors
///
/// Returns an invalid-response error for malformed JSON.
pub fn webhook_event_id(body: &[u8]) -> Result<Option<String>> {
    let payload: Value = serde_json::from_slice(body).map_err(|error| {
        Error::InvalidResponse(format!("Stripe webhook JSON is invalid: {error}"))
    })?;
    Ok(payload
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_string))
}

fn signature_value<'a>(signature_header: &'a str, key: &str) -> Option<&'a str> {
    signature_values(signature_header, key).into_iter().next()
}

fn signature_values<'a>(signature_header: &'a str, key: &str) -> Vec<&'a str> {
    signature_header
        .split(',')
        .filter_map(|part| {
            let (name, value) = part.trim().split_once('=')?;
            if name == key && !value.is_empty() {
                Some(value)
            } else {
                None
            }
        })
        .collect()
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right.iter())
        .fold(0_u8, |acc, (left, right)| acc | (left ^ right))
        == 0
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;

    #[tokio::test]
    async fn creates_a_payment_intent_with_integer_minor_units() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "id": "pi_1", "client_secret": "secret" }))
            .expect("response");
        let client = StripeClient::new("sk_test", transport.clone());
        let value = client
            .create_payment_intent(1234, "USD", &[("order".to_string(), "o-1".to_string())])
            .await
            .expect("intent");
        assert_eq!(value["id"], "pi_1");
        let request = transport.last_request().expect("request");
        let body = String::from_utf8(request.body.expect("body")).expect("utf8");
        assert!(body.contains("amount=1234"));
        assert!(body.contains("currency=usd"));
    }

    #[test]
    fn verifies_and_rejects_webhook_signatures() {
        let body = br#"{"id":"evt_1"}"#;
        let header = sign_webhook("whsec_test", r#"{"id":"evt_1"}"#, 1_700_000_000);
        assert!(verify_webhook_signature_at(
            "whsec_test",
            &header,
            body,
            1_700_000_000,
            300
        ));
        assert!(!verify_webhook_signature_at(
            "whsec_other",
            &header,
            body,
            1_700_000_000,
            300
        ));
        assert_eq!(
            webhook_event_id(body).expect("event"),
            Some("evt_1".to_string())
        );
    }
}

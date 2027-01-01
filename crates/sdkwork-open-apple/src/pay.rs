//! Apple Pay merchant validation and payment-token models.
//!
//! Apple Pay JS merchant validation must call Apple from a server transport configured with the
//! merchant identity certificate (mTLS). The `ApplePayMerchantClient` reuses the caller-supplied
//! [`HttpTransport`]; production deployments must provide an mTLS-capable transport.
//! Apple Pay payment tokens are encrypted for the PSP/acquirer; this crate parses the token
//! envelope but does not attempt merchant-side token decryption.

use std::sync::Arc;

use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const APPLE_PAY_SESSION_URL: &str =
    "https://apple-pay-gateway.apple.com/paymentservices/paymentSession";

/// Apple Pay merchant validation response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ApplePayMerchantSession {
    /// Base64 serialized merchant session returned to `ApplePaySession.completeMerchantValidation`.
    #[serde(default, rename = "merchantSession")]
    pub merchant_session: Option<String>,
    /// Merchant display name.
    #[serde(default, rename = "displayName")]
    pub display_name: Option<String>,
    /// Domain name.
    #[serde(default, rename = "domainName")]
    pub domain_name: Option<String>,
    /// Merchant identifier.
    #[serde(default, rename = "merchantIdentifier")]
    pub merchant_identifier: Option<String>,
    /// Epoch timestamp.
    #[serde(default, rename = "epochTimestamp")]
    pub epoch_timestamp: Option<i64>,
    /// Expiry timestamp.
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<i64>,
}

/// Apple Pay merchant validation client.
#[derive(Clone)]
pub struct ApplePayMerchantClient {
    merchant_identifier: String,
    display_name: String,
    transport: Arc<dyn HttpTransport>,
}

impl std::fmt::Debug for ApplePayMerchantClient {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ApplePayMerchantClient")
            .field("merchant_identifier", &self.merchant_identifier)
            .field("display_name", &self.display_name)
            .finish_non_exhaustive()
    }
}

impl ApplePayMerchantClient {
    /// Creates a merchant validation client.
    #[must_use]
    pub fn new(
        merchant_identifier: impl Into<String>,
        display_name: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            merchant_identifier: merchant_identifier.into(),
            display_name: display_name.into(),
            transport,
        }
    }

    /// Requests a merchant session from Apple Pay.
    ///
    /// `initiative_context` is the fully qualified domain name of the merchant website.
    ///
    /// # Errors
    ///
    /// Returns transport/provider errors or serialization errors.
    pub async fn request_merchant_session(
        &self,
        initiative_context: &str,
    ) -> Result<ApplePayMerchantSession> {
        let body = serde_json::json!({
            "merchantIdentifier": self.merchant_identifier,
            "displayName": self.display_name,
            "initiative": "web",
            "initiativeContext": initiative_context,
        });
        let request = HttpRequest::new(HttpMethod::Post, APPLE_PAY_SESSION_URL)
            .header("Accept", "application/json")
            .json_body(&body)?;
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Apple Pay response is not JSON: {error}"))
        })?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: text.chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        serde_json::from_value(value).map_err(Error::from)
    }
}

/// Apple Pay payment token header.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ApplePayTokenHeader {
    /// Ephemeral public key.
    #[serde(default, rename = "ephemeralPublicKey")]
    pub ephemeral_public_key: String,
    /// Public key hash.
    #[serde(default, rename = "publicKeyHash")]
    pub public_key_hash: String,
    /// Transaction id.
    #[serde(default, rename = "transactionId")]
    pub transaction_id: String,
    /// Application data.
    #[serde(default, rename = "applicationData")]
    pub application_data: Option<String>,
}

/// Apple Pay payment token envelope.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ApplePayPaymentToken {
    /// Token version.
    #[serde(default)]
    pub version: String,
    /// Encrypted payment data.
    #[serde(default)]
    pub data: String,
    /// Signature.
    #[serde(default)]
    pub signature: String,
    /// Token header.
    #[serde(default)]
    pub header: ApplePayTokenHeader,
}

/// Parses an Apple Pay payment token JSON object.
///
/// # Errors
///
/// Returns serialization errors for malformed tokens.
pub fn parse_apple_pay_payment_token(value: &Value) -> Result<ApplePayPaymentToken> {
    serde_json::from_value(value.clone()).map_err(Error::from)
}

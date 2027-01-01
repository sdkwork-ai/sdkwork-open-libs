//! Google Pay payment-data models and token extraction.
//!
//! Google Pay is a client-side tokenization SDK. Merchant servers receive `PaymentData` with a
//! `paymentMethodData.tokenizationData` token: `PAYMENT_GATEWAY` tokens are forwarded unchanged
//! to the configured PSP; `DIRECT` ECv2 tokens require PCI DSS scope and Google-approved
//! verification/decryption (Google recommends its Tink library). This module parses both forms
//! and exposes the gateway token without pretending to perform direct ECv2 decryption.

use sdkwork_open_core::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Parsed Google Pay `PaymentData`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GooglePayPaymentData {
    /// API major version.
    #[serde(default, rename = "apiVersion")]
    pub api_version: i32,
    /// API minor version.
    #[serde(default, rename = "apiVersionMinor")]
    pub api_version_minor: i32,
    /// Selected payment method data.
    #[serde(default, rename = "paymentMethodData")]
    pub payment_method_data: GooglePayPaymentMethodData,
    /// Payer email when requested.
    #[serde(default)]
    pub email: Option<String>,
    /// Billing address.
    #[serde(default, rename = "billingAddress")]
    pub billing_address: Option<Value>,
    /// Shipping address.
    #[serde(default, rename = "shippingAddress")]
    pub shipping_address: Option<Value>,
}

/// Selected Google Pay payment method.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GooglePayPaymentMethodData {
    /// Payment method type (`CARD`).
    #[serde(default, rename = "type")]
    pub method_type: String,
    /// Payment method description.
    #[serde(default)]
    pub description: Option<String>,
    /// Tokenization output.
    #[serde(default, rename = "tokenizationData")]
    pub tokenization_data: GooglePayTokenizationData,
    /// Method info.
    #[serde(default)]
    pub info: Option<Value>,
}

/// Tokenization data.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GooglePayTokenizationData {
    /// Tokenization type (`PAYMENT_GATEWAY` or `DIRECT`).
    #[serde(default, rename = "type")]
    pub tokenization_type: String,
    /// Opaque token.
    #[serde(default)]
    pub token: String,
}

/// Classified Google Pay tokenization mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GooglePayTokenization {
    /// PSP gateway token to forward to the configured payment gateway.
    PaymentGateway(String),
    /// Direct ECv2 token requiring merchant-side verification/decryption.
    Direct(String),
    /// Unknown or future tokenization type.
    Other {
        /// Tokenization type.
        tokenization_type: String,
        /// Raw token.
        token: String,
    },
}

impl GooglePayPaymentData {
    /// Classifies the tokenization mode of the selected payment method.
    #[must_use]
    pub fn tokenization(&self) -> GooglePayTokenization {
        let tokenization = &self.payment_method_data.tokenization_data;
        match tokenization.tokenization_type.as_str() {
            "PAYMENT_GATEWAY" => GooglePayTokenization::PaymentGateway(tokenization.token.clone()),
            "DIRECT" => GooglePayTokenization::Direct(tokenization.token.clone()),
            other => GooglePayTokenization::Other {
                tokenization_type: other.to_string(),
                token: tokenization.token.clone(),
            },
        }
    }

    /// Returns the PSP gateway token when the tokenization type is `PAYMENT_GATEWAY`.
    #[must_use]
    pub fn gateway_token(&self) -> Option<&str> {
        let tokenization = &self.payment_method_data.tokenization_data;
        (tokenization.tokenization_type == "PAYMENT_GATEWAY").then_some(tokenization.token.as_str())
    }
}

/// Parses Google Pay `PaymentData` from JSON.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] or serialization errors for malformed payment data.
pub fn parse_google_pay_payment_data(value: &Value) -> Result<GooglePayPaymentData> {
    serde_json::from_value(value.clone()).map_err(Error::from)
}

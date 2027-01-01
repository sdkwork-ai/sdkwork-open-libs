//! Payment provider abstraction and error model.

use async_trait::async_trait;
use thiserror::Error;

use crate::types::{
    PaymentIntent, PaymentNotification, PaymentQuery, PaymentRequest, RefundRequest, RefundResult,
};

/// Payment error model shared by provider adapters.
#[derive(Debug, Error)]
pub enum PaymentError {
    /// Underlying provider error.
    #[error("payment provider error: {0}")]
    Provider(String),
    /// The provider does not support the requested scene or operation.
    #[error("unsupported payment scene: {0}")]
    UnsupportedScene(String),
    /// Invalid input.
    #[error("invalid payment input: {0}")]
    InvalidInput(String),
    /// Signature or notification verification failed.
    #[error("payment verification failed")]
    Verification,
    /// JSON serialization error.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Common payment provider port.
#[async_trait]
pub trait PaymentProvider: Send + Sync {
    /// Stable provider name (for example `wechat_pay`, `alipay`).
    fn provider(&self) -> &'static str;

    /// Creates a payment intent.
    async fn create_payment(&self, request: &PaymentRequest)
    -> Result<PaymentIntent, PaymentError>;

    /// Queries a payment by merchant order number.
    async fn query_payment(&self, out_trade_no: &str) -> Result<PaymentQuery, PaymentError>;

    /// Applies for a refund.
    async fn refund(&self, request: &RefundRequest) -> Result<RefundResult, PaymentError>;

    /// Verifies and normalizes an asynchronous notification.
    async fn verify_notification(
        &self,
        headers: &[(String, String)],
        body: &str,
    ) -> Result<PaymentNotification, PaymentError>;
}

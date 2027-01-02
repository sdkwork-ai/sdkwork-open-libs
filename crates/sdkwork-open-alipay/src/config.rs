//! Alipay gateway and credential configuration.

use std::fmt;

/// Production Alipay open API gateway.
pub const ALIPAY_GATEWAY: &str = "https://openapi.alipay.com/gateway.do";
/// Alipay sandbox open API gateway.
pub const ALIPAY_SANDBOX_GATEWAY: &str = "https://openapi-sandbox.dl.alipaydev.com/gateway.do";
/// Alipay OAuth authorization host.
pub const ALIPAY_AUTH_BASE: &str = "https://openauth.alipay.com";

/// Alipay application credentials.
#[derive(Clone)]
pub struct AlipayCredentials {
    /// Application id (`app_id`).
    pub app_id: String,
    /// Application RSA private key PEM (PKCS#8 or PKCS#1).
    pub private_key_pem: String,
    /// Alipay public key PEM used to verify responses and asynchronous notifications.
    pub alipay_public_key_pem: Option<String>,
    /// Gateway URL.
    pub gateway: String,
    /// Signature type (`RSA2`).
    pub sign_type: String,
    /// Request charset (`utf-8`).
    pub charset: String,
    /// ISV service-provider authorization token (`app_auth_token`).
    pub app_auth_token: Option<String>,
}

impl fmt::Debug for AlipayCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AlipayCredentials")
            .field("app_id", &self.app_id)
            .field("gateway", &self.gateway)
            .field("is_service_provider", &self.app_auth_token.is_some())
            .field("has_private_key", &!self.private_key_pem.is_empty())
            .finish_non_exhaustive()
    }
}

impl AlipayCredentials {
    /// Creates direct-application credentials with the production gateway.
    #[must_use]
    pub fn new(app_id: impl Into<String>, private_key_pem: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            private_key_pem: private_key_pem.into(),
            alipay_public_key_pem: None,
            gateway: ALIPAY_GATEWAY.to_string(),
            sign_type: "RSA2".to_string(),
            charset: "utf-8".to_string(),
            app_auth_token: None,
        }
    }

    /// Sets the Alipay public key used for response and notify verification.
    #[must_use]
    pub fn with_alipay_public_key(mut self, pem: impl Into<String>) -> Self {
        self.alipay_public_key_pem = Some(pem.into());
        self
    }

    /// Sets the gateway URL.
    #[must_use]
    pub fn with_gateway(mut self, gateway: impl Into<String>) -> Self {
        self.gateway = gateway.into();
        self
    }

    /// Enables ISV service-provider mode by adding `app_auth_token` to every request.
    #[must_use]
    pub fn with_app_auth_token(mut self, app_auth_token: impl Into<String>) -> Self {
        self.app_auth_token = Some(app_auth_token.into());
        self
    }
}

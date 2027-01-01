//! Payment client credentials and configuration.

use std::fmt;

use sdkwork_wechat_protocol::config::DEFAULT_PAYMENT_BASE_URL;

/// Credentials shared by direct-merchant and service-provider APIv3 clients.
#[derive(Clone)]
pub struct PaymentCredentials {
    /// Merchant id used in the Authorization header (direct `mchid` or partner `sp_mchid`).
    pub mch_id: String,
    /// Merchant certificate serial number.
    pub serial_no: String,
    /// Merchant RSA private key in PKCS#8 or PKCS#1 PEM.
    pub private_key_pem: String,
    /// APIv3 key (exactly 32 bytes) used to decrypt notification resources.
    pub api_v3_key: String,
    /// Optional WeChat Pay public key PEM used to verify responses and notifications.
    pub platform_public_key_pem: Option<String>,
    /// WeChat Pay API origin.
    pub base_url: String,
}

impl fmt::Debug for PaymentCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PaymentCredentials")
            .field("mch_id", &self.mch_id)
            .field("serial_no", &self.serial_no)
            .field("base_url", &self.base_url)
            .field("has_private_key", &!self.private_key_pem.is_empty())
            .field("has_api_v3_key", &!self.api_v3_key.is_empty())
            .field(
                "has_platform_public_key",
                &self.platform_public_key_pem.is_some(),
            )
            .finish_non_exhaustive()
    }
}

impl PaymentCredentials {
    /// Creates credentials with the production origin and no response verifier.
    #[must_use]
    pub fn new(
        mch_id: impl Into<String>,
        serial_no: impl Into<String>,
        private_key_pem: impl Into<String>,
        api_v3_key: impl Into<String>,
    ) -> Self {
        Self {
            mch_id: mch_id.into(),
            serial_no: serial_no.into(),
            private_key_pem: private_key_pem.into(),
            api_v3_key: api_v3_key.into(),
            platform_public_key_pem: None,
            base_url: DEFAULT_PAYMENT_BASE_URL.to_string(),
        }
    }

    /// Sets the WeChat Pay public key used to verify response and notification signatures.
    #[must_use]
    pub fn with_platform_public_key(mut self, public_key_pem: impl Into<String>) -> Self {
        self.platform_public_key_pem = Some(public_key_pem.into());
        self
    }

    /// Replaces the API origin.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }
}

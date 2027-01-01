//! Typed errors for WeChat Pay clients.

use thiserror::Error;

/// Payment result alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Convenience alias.
pub type PaymentError = Error;

/// Errors produced by WeChat Pay request signing, transport, decryption, or API responses.
#[derive(Debug, Error)]
pub enum Error {
    /// Shared protocol error (transport or URL).
    #[error(transparent)]
    Protocol(#[from] sdkwork_wechat_protocol::Error),
    /// WeChat Pay API error envelope.
    #[error("wechat pay API error ({status}) {code}: {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// WeChat Pay string error code.
        code: String,
        /// WeChat Pay error message.
        message: String,
    },
    /// JSON serialization or deserialization failed.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    /// Caller input was invalid.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// Configuration was incomplete or invalid.
    #[error("configuration error: {0}")]
    Config(String),
    /// A cryptographic operation failed.
    #[error("cryptography error: {0}")]
    Crypto(String),
    /// Signature verification failed.
    #[error("wechat pay signature verification failed")]
    Signature,
    /// A URL could not be assembled.
    #[error("url error: {0}")]
    Url(#[from] url::ParseError),
    /// Base64 decoding failed.
    #[error("base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),
    /// System clock was unavailable.
    #[error("clock error: {0}")]
    Clock(String),
}

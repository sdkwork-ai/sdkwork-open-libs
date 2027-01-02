//! Provider-neutral error model.

use thiserror::Error;

/// Crate result alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors produced by open-platform request construction, transport, or API responses.
#[derive(Debug, Error)]
pub enum Error {
    /// The underlying HTTP transport failed before a response was received.
    #[error("transport error: {0}")]
    Transport(String),
    /// The response used an unexpected non-success HTTP status without a provider error body.
    #[error("HTTP status {status}: {body}")]
    HttpStatus {
        /// HTTP status code.
        status: u16,
        /// Bounded, UTF-8-lossy response body.
        body: String,
    },
    /// WeChat-style numeric API error envelope.
    #[error("API error {errcode}: {errmsg}")]
    Api {
        /// Numeric provider error code.
        errcode: i64,
        /// Provider error message.
        errmsg: String,
    },
    /// Generic provider error envelope with a string code (OAuth2, Graph API, X, Alipay, etc.).
    #[error("provider error {code}: {message}")]
    Provider {
        /// Provider error code.
        code: String,
        /// Provider error message.
        message: String,
        /// Optional HTTP status.
        status: Option<u16>,
    },
    /// The response body could not be decoded into the requested type.
    #[error("invalid response: {0}")]
    InvalidResponse(String),
    /// JSON serialization or deserialization failed.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    /// Caller input was rejected before a network request was made.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// Access-token acquisition or configuration failed.
    #[error("access token error: {0}")]
    Token(String),
    /// A cryptographic operation failed.
    #[error("cryptography error: {0}")]
    Crypto(String),
    /// Signature verification failed.
    #[error("signature verification failed")]
    Signature,
    /// A URL could not be assembled.
    #[error("url error: {0}")]
    Url(#[from] url::ParseError),
    /// Base64 decoding failed.
    #[error("base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),
    /// Configuration was missing or invalid.
    #[error("configuration error: {0}")]
    Config(String),
}

impl Error {
    /// Returns the numeric WeChat-style error code when present.
    #[must_use]
    pub fn errcode(&self) -> Option<i64> {
        match self {
            Self::Api { errcode, .. } => Some(*errcode),
            Self::Provider { status, .. } => status.map(i64::from),
            _ => None,
        }
    }

    /// Returns the provider string error code when present.
    #[must_use]
    pub fn provider_code(&self) -> Option<&str> {
        match self {
            Self::Provider { code, .. } => Some(code),
            _ => None,
        }
    }

    /// Returns true when the provider reported an invalid or expired access token.
    #[must_use]
    pub fn is_token_invalid(&self) -> bool {
        match self {
            Self::Api { errcode, .. } => matches!(*errcode, 40001 | 40014 | 41001 | 42001),
            Self::Provider { code, .. } => {
                let lower = code.to_ascii_lowercase();
                lower.contains("invalid_token")
                    || lower == "invalid_grant"
                    || lower == "expired_token"
                    || lower == "token_expired"
            }
            _ => false,
        }
    }

    /// Returns true when the provider reported a system-busy response that may be retried.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Api { errcode, .. } => matches!(*errcode, -1 | 45002 | 45009),
            Self::Provider { status, .. } => matches!(status, Some(429 | 500 | 502 | 503 | 504)),
            _ => false,
        }
    }

    /// Builds a WeChat-style numeric API error.
    #[must_use]
    pub fn api(errcode: i64, errmsg: impl Into<String>) -> Self {
        Self::Api {
            errcode,
            errmsg: errmsg.into(),
        }
    }

    /// Builds a generic provider error.
    #[must_use]
    pub fn provider(
        code: impl Into<String>,
        message: impl Into<String>,
        status: Option<u16>,
    ) -> Self {
        Self::Provider {
            code: code.into(),
            message: message.into(),
            status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_wechat_token_and_transient_errors() {
        for code in [40001, 40014, 41001, 42001] {
            assert!(Error::api(code, "token rejected").is_token_invalid());
        }
        assert!(!Error::api(40013, "invalid appid").is_token_invalid());
        for code in [-1, 45002, 45009] {
            assert!(Error::api(code, "busy").is_retryable());
        }
        assert!(!Error::api(40013, "invalid appid").is_retryable());
    }
}

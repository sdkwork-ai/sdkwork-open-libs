//! Google open-platform client.
//!
//! Covers Google OAuth 2.0, OIDC user info, service-account RS256 JWT token providers,
//! generic Google REST API access, and Google Pay payment-data parsing.
//!
//! # Example
//!
//! ```
//! use sdkwork_open_google::GoogleOAuthClient;
//! # use sdkwork_open_core::test_support::MockTransport;
//! # use std::sync::Arc;
//! let oauth = GoogleOAuthClient::new("client_id", "client_secret", Arc::new(MockTransport::new()));
//! let url = oauth.authorize_url("https://example.com/cb", "state", &["openid", "email"], None)?;
//! assert!(url.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
//! # Ok::<(), sdkwork_open_core::Error>(())
//! ```

#![warn(missing_docs)]

pub mod client;
pub mod fcm;
pub mod fcm_client;
pub mod identity;
pub mod oauth;
pub mod pay;
pub mod scopes;
pub mod service_account;
pub mod tts;

pub use client::GoogleApiClient;
pub use fcm_client::{FCM_PROVIDER_CODE, FcmClient};
pub use identity::{GOOGLE_JWKS_URL, GoogleIdTokenClaims, GoogleIdTokenVerifier};
pub use oauth::{GoogleOAuthClient, GoogleToken, GoogleUserInfo};
pub use pay::{GooglePayPaymentData, GooglePayTokenization, parse_google_pay_payment_data};
pub use service_account::{
    GoogleServiceAccount, GoogleServiceAccountTokenProvider, jwt_bearer_token_form,
    parse_google_token_response,
};

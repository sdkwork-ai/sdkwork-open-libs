//! Apple open-platform client.
//!
//! Covers Sign in with Apple (ES256 client secret + token exchange), App Store Server API
//! authentication/transactions, and Apple Pay merchant-validation and payment-token models.
//!
//! # Example
//!
//! ```
//! use sdkwork_open_apple::AppleKey;
//! let key = AppleKey::new("TEAMID", "KEYID", "-----BEGIN PRIVATE KEY-----\n...\n-----END PRIVATE KEY-----");
//! assert_eq!(key.team_id, "TEAMID");
//! ```

#![warn(missing_docs)]

pub mod apns;
pub mod apns_client;
pub mod app_store;
pub mod config;
pub mod identity;
pub mod jwt;
pub mod pay;
pub mod sign_in;

pub use apns_client::{APNS_PROVIDER_CODE, ApnsClient, ApnsClientConfig};
pub use app_store::{AppStoreEnvironment, AppStoreServerClient};
pub use config::AppleKey;
pub use identity::{APPLE_JWKS_URL, AppleIdTokenClaims, AppleIdTokenVerifier};
pub use jwt::AppleJwtSigner;
pub use pay::{
    ApplePayMerchantClient, ApplePayMerchantSession, ApplePayPaymentToken, ApplePayTokenHeader,
    parse_apple_pay_payment_token,
};
pub use sign_in::{
    AppleAuthClient, AppleToken, generate_client_secret, is_private_key, verify_apple_id_token,
};

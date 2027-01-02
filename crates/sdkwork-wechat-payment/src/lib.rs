//! WeChat Pay APIv3 client with direct-merchant and service-provider modes.
//!
//! - [`PaymentClient`] signs and calls direct-merchant APIs.
//! - [`PartnerPaymentClient`] calls service-provider (partner) APIs with `sp_mchid`/`sp_appid`
//!   from the client and `sub_mchid`/`sub_appid` from each request.
//! - [`notify`] verifies callback signatures and decrypts AES-256-GCM resources.
//! - APIv2 XML helpers live in [`v2`].
//!
//! # Example
//!
//! ```
//! use sdkwork_wechat_payment::sign::generate_nonce;
//! use sdkwork_wechat_payment::NotificationHeaders;
//!
//! let nonce = generate_nonce(16);
//! assert_eq!(nonce.len(), 16);
//! let headers = NotificationHeaders { timestamp: "1".into(), nonce: "n".into(), signature: "s".into(), serial: "x".into() };
//! assert_eq!(headers.timestamp, "1");
//! ```

#![warn(missing_docs)]

pub mod config;
mod core;
pub mod direct;
pub mod error;
pub mod models;
pub mod notify;
pub mod partner;
pub mod provider;
pub mod sign;
pub mod v2;

pub use config::PaymentCredentials;
pub use direct::PaymentClient;
pub use error::{Error, PaymentError, Result};
pub use notify::{
    DecryptedResource, NotificationEnvelope, NotificationHeaders, NotificationResource,
    decrypt_notification_bytes, verify_and_decrypt_notification, verify_notification,
};
pub use partner::PartnerPaymentClient;
pub use sign::{AppPayParams, JsapiPayParams, MerchantSigner, PlatformVerifier};

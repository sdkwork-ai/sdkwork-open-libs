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
pub mod protocol;
pub mod provider;
pub mod sign;
pub mod v2;

pub use config::PaymentCredentials;
pub use direct::PaymentClient;
pub use error::{Error, PaymentError, Result};
pub use notify::{
    DecryptedResource, NotificationEnvelope, NotificationHeaders, NotificationResource,
    decrypt_notification_bytes, notification_sign_payload, verify_and_decrypt_notification,
    verify_notification,
};
pub use partner::PartnerPaymentClient;
pub use protocol::{
    DOMESTIC_REFUND_PATH, ResponseSignatureHeaders, TRANSACTION_APP_PATH, TRANSACTION_H5_PATH,
    TRANSACTION_JSAPI_PATH, TRANSACTION_NATIVE_PATH, WeChatPayOperationResponse, app_invoke_params,
    app_pay_sign_payload, authorization_header, jsapi_invoke_params, jsapi_pay_sign_payload,
    parse_operation_response, parse_response_signature_headers, pay_path_for_key,
    refund_query_path, request_sign_payload, signed_response_payload, transaction_close_path,
    transaction_query_path, verify_signed_response, webhook_event_id, webhook_timestamp_is_fresh,
};
pub use sign::{AppPayParams, JsapiPayParams, MerchantSigner, PlatformVerifier};

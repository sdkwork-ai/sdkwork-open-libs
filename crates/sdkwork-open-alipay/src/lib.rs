//! Alipay open-platform client.
//!
//! Supports the standard Alipay gateway (RSA2 request signing), user OAuth, ISV
//! `app_auth_token` (service-provider) mode, trade payment APIs, and asynchronous notify
//! verification. Any Alipay open API method can be called through the signed gateway escape
//! hatch [`AlipayClient::execute`] / [`AlipayClient::execute_params`].
//!
//! # Example
//!
//! ```
//! use sdkwork_open_alipay::AlipayCredentials;
//!
//! let credentials = AlipayCredentials::new("2021000000000000", "-----BEGIN PRIVATE KEY-----\n...\n-----END PRIVATE KEY-----");
//! assert_eq!(credentials.gateway, "https://openapi.alipay.com/gateway.do");
//! ```

#![warn(missing_docs)]

pub mod client;
pub mod config;
pub mod models;
pub mod provider;

pub use client::{
    AlipayClient, build_signed_request, load_private_key, load_public_key, parse_oauth_token_body,
    sign_content, sign_params, sign_request_content, verify_notify_content, verify_signature,
};
pub use config::{ALIPAY_AUTH_BASE, ALIPAY_GATEWAY, ALIPAY_SANDBOX_GATEWAY, AlipayCredentials};
pub use models::{
    AlipayAppAuthToken, AlipayNotify, AlipayOAuthToken, AlipayTradePagePayRequest,
    AlipayTradePrecreateRequest, AlipayTradePrecreateResponse, AlipayTradeQueryResponse,
    AlipayTradeRefundRequest, AlipayTradeRefundResponse, AlipayUserInfo,
};

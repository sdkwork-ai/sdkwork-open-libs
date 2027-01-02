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
pub mod gateway;
pub mod models;
pub mod provider;

pub use client::{
    AlipayClient, build_signed_request, load_private_key, load_public_key, parse_oauth_token_body,
    sign_content, sign_params, sign_request_content, verify_notify_content, verify_signature,
};
pub use config::{ALIPAY_AUTH_BASE, ALIPAY_GATEWAY, ALIPAY_SANDBOX_GATEWAY, AlipayCredentials};
pub use gateway::{
    AlipayOperationResponse, AlipayResponseError, AlipayTradeBizContent, METHOD_TRADE_APP_PAY,
    METHOD_TRADE_CREATE, METHOD_TRADE_PAGE_PAY, METHOD_TRADE_PRECREATE, METHOD_TRADE_WAP_PAY,
    PRODUCT_FAST_INSTANT_TRADE_PAY, PRODUCT_QUICK_WAP_WAY, build_trade_biz_content,
    canonical_form_payload, decode_html_entities, extract_pay_form, form_field_value,
    form_fields_to_json, method_for_key, normalize_redirect_response, notify_sign_fields,
    parse_form_fields, parse_operation_response, percent_decode_component, timeout_express_until,
    unwrap_response_payload,
};
pub use models::{
    AlipayAppAuthToken, AlipayNotify, AlipayOAuthToken, AlipayTradePagePayRequest,
    AlipayTradePrecreateRequest, AlipayTradePrecreateResponse, AlipayTradeQueryResponse,
    AlipayTradeRefundRequest, AlipayTradeRefundResponse, AlipayUserInfo,
};

//! WeChat Open Platform third-party (component) service-provider client.
//!
//! This crate owns component-level and authorizer-level access tokens, pre-authorization,
//! authorization queries, authorizer information, option management, and encrypted callback
//! handling. It depends only on `sdkwork-wechat-protocol`, not on any business domain crate.
//!
//! # Example
//!
//! ```
//! use sdkwork_wechat_open_platform::MemoryVerifyTicketProvider;
//! use std::sync::Arc;
//!
//! let tickets = Arc::new(MemoryVerifyTicketProvider::new("ticket_demo"));
//! tickets.update("ticket_next");
//! assert!(!tickets.is_empty());
//! ```

#![warn(missing_docs)]

pub mod callback;
pub mod client;
pub mod models;
pub mod token;

pub use callback::{ComponentCallbackCrypto, VerifyTicketMessage};
pub use client::{MOBILE_AUTHORIZATION_PAGE, OpenPlatformClient, PC_AUTHORIZATION_PAGE};
pub use models::{
    AuthorizationInfo, AuthorizerInfo, AuthorizerInfoResponse, AuthorizerListResponse,
    AuthorizerOption, AuthorizerSummary, AuthorizerTokenResponse, FuncScopeCategory, FuncScopeInfo,
    PreAuthCode, QueryAuthResponse, SetAuthorizerOptionResponse, TypeInfo,
};
pub use token::{
    AuthorizerTokenProvider, ComponentTokenProvider, ComponentVerifyTicketProvider,
    MemoryVerifyTicketProvider, MutableVerifyTicketProvider, StaticVerifyTicketProvider,
};

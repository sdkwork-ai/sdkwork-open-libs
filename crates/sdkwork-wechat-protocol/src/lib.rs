//! Shared protocol primitives for the SDKWork WeChat Open API client.
//!
//! This crate is the only shared dependency of the WeChat domain crates. It owns:
//!
//! - the HTTP transport abstraction ([`transport::WechatTransport`]) and a reqwest implementation;
//! - typed errors ([`error::WechatError`]);
//! - access-token providers ([`token::AccessTokenProvider`]) and mode-independent app credentials;
//! - the JSON request executor ([`api::WechatApi`]);
//! - signature, AES-CBC callback crypto, XML helpers, and the complete official endpoint catalog.
//!
//! # Example
//!
//! ```
//! use sdkwork_wechat_protocol::{Query, WechatConfig};
//! use std::time::Duration;
//!
//! let config = WechatConfig::default();
//! let query = Query::new().push("appid", "wx_demo");
//! assert_eq!(config.timeout, Duration::from_secs(15));
//! assert_eq!(query.pairs()[0].0, "appid");
//! ```

#![warn(missing_docs)]

pub mod api;
pub mod app;
pub mod catalog;
pub mod config;
pub mod credentials;
pub mod crypto;
pub mod error;
pub mod multipart;
pub mod query;
pub mod token;
pub mod transport;
pub mod xml;

#[cfg(feature = "test-support")]
pub mod test_support;

pub use api::WechatApi;
pub use app::WechatApp;
pub use config::WechatConfig;
pub use credentials::AppCredentials;
pub use error::{Error, Result, WechatError};
pub use query::Query;
pub use token::{AccessToken, AccessTokenProvider, StaticTokenProvider, TokenConfig, TokenMode};
pub use transport::{HttpMethod, HttpRequest, HttpResponse, WechatTransport};

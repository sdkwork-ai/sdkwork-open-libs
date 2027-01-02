//! Goofish (Xianyu) LWP WebSocket protocol helpers.
//!
//! Frame construction, identifier/cookie parsing, endpoint metadata, and sync-payload
//! decoding live here so consumers keep only transport and business orchestration.

#![warn(missing_docs)]

pub mod protocol;
pub mod sync;

/// Goofish WebSocket endpoint.
pub const GOOFISH_WS_URL: &str = "wss://wss-goofish.dingtalk.com/";
/// Origin header value used by the Goofish web client.
pub const GOOFISH_ORIGIN: &str = "https://www.goofish.com";
/// User-Agent header value used by the SDKWork customer-service connector.
pub const GOOFISH_USER_AGENT: &str = "Mozilla/5.0 (compatible; SDKWork-CustomerService/0.1)";

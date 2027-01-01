//! X (Twitter) API v2 client.
//!
//! Implements OAuth 2.0 Authorization Code with PKCE, bearer-token app-only access, typed
//! tweet/user endpoints, and generic REST access for the X API v2.
//!
//! # Example
//!
//! ```
//! use sdkwork_open_x::XClient;
//! # use sdkwork_open_core::test_support::MockTransport;
//! # use std::sync::Arc;
//! let client = XClient::app_only("bearer_demo", Arc::new(MockTransport::new()));
//! assert_eq!(client.base_url(), "https://api.x.com/2");
//! ```

#![warn(missing_docs)]

pub mod client;
pub mod models;
pub mod oauth;
pub mod oauth1;

pub use client::XClient;
pub use models::{CreateTweetRequest, XEnvelope, XReply, XTweet, XUser};
pub use oauth::{XOAuth2Client, XToken};
pub use oauth1::{XOAuth1Client, XOAuth1Credentials};

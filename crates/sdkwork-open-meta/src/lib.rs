//! Meta Graph API client.
//!
//! Covers Facebook Login, Graph API calls, Instagram Graph content publishing, WhatsApp Cloud
//! API messaging, appsecret_proof, and webhook signature verification.
//!
//! # Example
//!
//! ```
//! use sdkwork_open_meta::MetaCredentials;
//! let credentials = MetaCredentials::new("app_id", "app_secret");
//! assert_eq!(credentials.graph_version, "v23.0");
//! ```

#![warn(missing_docs)]

pub mod client;
pub mod config;
pub mod models;
pub mod webhook;

pub use client::MetaClient;
pub use config::MetaCredentials;
pub use models::MetaToken;
pub use webhook::{
    MetaWebhook, MetaWebhookEntry, parse_verified_webhook, parse_webhook, verify_webhook_challenge,
    verify_webhook_signature,
};

//! Weibo open-platform client.
//!
//! Covers Weibo OAuth2, user verification, statuses/timeline operations, and generic v2 API
//! access. Weibo uses per-app OAuth tokens and has no service-provider (ISV) mode; multi-tenant
//! callers inject a token provider per user.
//!
//! # Example
//!
//! ```
//! use sdkwork_open_weibo::WeiboCredentials;
//! let credentials = WeiboCredentials::new("app_key", "app_secret");
//! assert_eq!(credentials.base_url, "https://api.weibo.com");
//! ```

#![warn(missing_docs)]

pub mod client;
pub mod config;
pub mod models;

pub use client::WeiboClient;
pub use config::WeiboCredentials;
pub use models::{
    WeiboComment, WeiboCommentList, WeiboFavorite, WeiboFavoriteList, WeiboOAuthToken, WeiboStatus,
    WeiboUser, WeiboUserList,
};

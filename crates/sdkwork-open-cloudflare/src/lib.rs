//! Cloudflare API protocol metadata and response parsing helpers.
//!
//! Covers the Cloudflare API v4 base endpoint, GraphQL CDN usage analytics,
//! and DNS API URL/payload/response helpers. HTTP transport and credential
//! storage stay with the consuming service.

#![warn(missing_docs)]

pub mod cdn;
pub mod dns;

pub use cdn::{
    CLOUDFLARE_API_BASE_URL, CLOUDFLARE_GRAPHQL_URL, CloudflareCdnUsageGroup, cdn_usage_request,
    graphql_error_message, parse_cdn_usage_groups,
};

//! Shared cross-platform primitives for SDKWork open-platform client crates.
//!
//! This crate is intentionally provider-neutral: it owns HTTP transport, typed errors,
//! access-token provider traits, query/multipart helpers, and PKCE utilities. Platform-specific
//! signing, catalogs, and crypto stay in each platform crate.

#![warn(missing_docs)]

pub mod error;
pub mod external_links;
pub mod multipart;
pub mod oauth;
pub mod query;
pub mod social;
pub mod token;
pub mod transport;
pub mod webhook;

#[cfg(feature = "test-support")]
pub mod test_support;

pub use error::{Error, Result};
pub use multipart::{MultipartFile, MultipartForm};
pub use oauth::{PkcePair, generate_nonce, generate_pkce};
pub use query::Query;
pub use token::{AccessToken, AccessTokenProvider, DEFAULT_TOKEN_TTL_SECONDS, StaticTokenProvider};
pub use transport::{HttpMethod, HttpRequest, HttpResponse, HttpTransport};

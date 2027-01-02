//! HuggingFace Hub client ownership and re-export.
//!
//! Consumer repositories depend on this crate instead of pinning `hf-hub`
//! directly; the Hub protocol client remains available under [`hf_hub`].

#![warn(missing_docs)]

/// Re-exported HuggingFace Hub client library.
pub use hf_hub;

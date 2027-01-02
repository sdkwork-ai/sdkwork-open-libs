#![allow(
    missing_docs,
    clippy::must_use_candidate,
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::match_like_matches_macro,
    clippy::items_after_test_module
)]

mod config;
mod opendal_store;

pub use config::{OpendalS3ProviderParts, OpendalS3ProviderProfile, OpendalS3StoreConfig};
pub use opendal_store::OpendalS3DriveObjectStore;

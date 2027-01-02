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
mod inventory_region;
mod s3_store;

pub use config::{S3ProviderProfile, S3StoreConfig};
pub use inventory_region::{InventoryHttpClient, InventoryRegionCapture, bucket_locations};
pub use s3_store::S3DriveObjectStore;

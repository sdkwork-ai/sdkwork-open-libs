//! Huawei Cloud open-platform client foundations.
//!
//! Provider protocol metadata, request construction, and response helpers live
//! here; consumers retain policy, runtime transport, and domain mapping.

#![warn(missing_docs)]

/// Huawei Cloud AppStage Knowledge Center protocol support.
pub mod knowledge;
/// Huawei Push Kit server adapter.
pub mod push;

pub use push::{HMS_PROVIDER_CODE, HMS_SEND_ORIGIN, HMS_TOKEN_URL, HmsClient, HmsCredentials};

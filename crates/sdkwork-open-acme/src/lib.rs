//! ACME directory metadata and CA capability/CAA profiles.

#![warn(missing_docs)]

/// Re-exported ACME protocol client library.
pub use instant_acme;

pub mod caa;

pub use caa::{
    AcmeDirectoryProfile, CA_PROFILE_LETS_ENCRYPT_PRODUCTION, CA_PROFILE_LETS_ENCRYPT_STAGING,
    LETS_ENCRYPT_PRODUCTION_DIRECTORY, LETS_ENCRYPT_STAGING_DIRECTORY, acme_directory_ca_profile,
    acme_directory_profile,
};

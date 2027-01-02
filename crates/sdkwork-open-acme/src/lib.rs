//! ACME directory metadata, CA capability/CAA profiles, ARI certificate identifiers, and revocation reasons.

#![warn(missing_docs)]

/// Re-exported ACME protocol client library.
pub use instant_acme;

pub mod ari;
pub mod caa;
pub mod revoke;

pub use ari::{
    CertificateIdentifierError, certificate_identifier_from_parts, certificate_identifier_from_pem,
};
pub use revoke::CertificateRevocationReason;

pub use caa::{
    AcmeDirectoryProfile, CA_PROFILE_LETS_ENCRYPT_PRODUCTION, CA_PROFILE_LETS_ENCRYPT_STAGING,
    LETS_ENCRYPT_PRODUCTION_DIRECTORY, LETS_ENCRYPT_STAGING_DIRECTORY, acme_directory_ca_profile,
    acme_directory_profile,
};

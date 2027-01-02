//! ACME directory metadata, CA capability/CAA profiles, challenge vocabulary, DNS-01 helpers, ARI certificate identifiers, and revocation reasons.

#![warn(missing_docs)]

/// Re-exported ACME protocol client library.
pub use instant_acme;

pub mod ari;
pub mod caa;
pub mod challenge;
pub mod dns01;
pub mod revoke;

pub use ari::{
    CertificateIdentifierError, certificate_identifier_from_parts, certificate_identifier_from_pem,
};
pub use challenge::{
    CHALLENGE_METHOD_AUTO, CHALLENGE_METHOD_DNS_01, CHALLENGE_METHOD_HTTP_01, ChallengeMethodError,
    DeclaredChallengeMethod, ResolvedChallenge, contains_wildcard_identifier,
    is_wildcard_identifier,
};
pub use dns01::{
    ACME_CHALLENGE_LABEL, dns_relative_record_name, dns01_record_name, dns01_txt_value,
    normalize_dns_name, normalized_identifier_base,
};
pub use revoke::CertificateRevocationReason;

pub use caa::{
    AcmeDirectoryProfile, CA_PROFILE_LETS_ENCRYPT_PRODUCTION, CA_PROFILE_LETS_ENCRYPT_STAGING,
    LETS_ENCRYPT_PRODUCTION_DIRECTORY, LETS_ENCRYPT_STAGING_DIRECTORY, acme_directory_ca_profile,
    acme_directory_profile,
};

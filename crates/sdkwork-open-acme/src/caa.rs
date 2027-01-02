//! ACME directory profile: the CA identity a CAA check matches against, plus
//! the certificate shapes that directory can actually issue.
//!
//! RFC 8659 §4.2 matches a CAA `issue`/`issuewild` property against the CA's
//! *issuer-domain-name*, never against the ACME API hostname. Let's Encrypt's
//! identity is `letsencrypt.org` while its API lives at
//! `acme-v02.api.letsencrypt.org`, and ZeroSSL's identities are the Sectigo
//! family rather than `zerossl.com`, so the mapping cannot be derived from the
//! API host and cannot be guessed from the product name.
//!
//! The authoritative source is the ACME directory metadata's `caaIdentities`
//! field (RFC 8555 §7.1.1), which is a list rather than a single value.
//! `instant-acme` 0.8 keeps `Directory`/`Meta` crate-private and exposes no
//! accessor, so the table below is the current source of truth. When a future
//! release exposes the metadata this function should read it and the table
//! should become the offline fallback. An unknown directory returns `None`,
//! which callers must treat as "not evaluable" rather than as an authorization.

/// What an ACME directory is able to issue, and the CA identity CAA checks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcmeDirectoryProfile {
    /// The CAA `issuer-domain-name` values this CA recognizes as itself
    /// (`meta.caaIdentities`). An `issue`/`issuewild` property matching any of
    /// these authorizes the CA.
    pub issuer_domains: &'static [&'static str],
    /// Whether the directory issues certificates for wildcard identifiers.
    /// A hostname-only API cannot express `*.example.com`, so a wildcard order
    /// must be refused before it burns CA rate-limit budget.
    pub supports_wildcard: bool,
    /// Whether one certificate may carry more than one DNS identifier.
    pub supports_multi_domain: bool,
}

/// The profile for a supported ACME directory, or `None` when unknown.
///
/// The URL is normalized before matching because operators write directory URLs
/// inconsistently: the scheme and host are case-insensitive, and a trailing `/`
/// is not significant.
#[must_use]
pub fn acme_directory_profile(directory_url: &str) -> Option<&'static AcmeDirectoryProfile> {
    let normalized = normalize_directory_url(directory_url)?;
    ACME_DIRECTORY_PROFILES
        .iter()
        .find_map(|(directory, profile)| (*directory == normalized).then_some(profile))
}

/// The wire-vocabulary `caProfile` value an issue request carries for a
/// directory, for the two Let's Encrypt directories.
///
/// The answer names where orders are actually sent, so a deployment whose
/// `SDKWORK_WEBSERVER_ACME_PROFILE` label disagrees with its
/// `SDKWORK_WEBSERVER_ACME_DIRECTORY_URL` — a staging environment rehearsing
/// against the production directory — still reports the CA the certificate
/// will really come from. `None` for every other directory: the caller falls
/// back to its own configured flag, which is the best available answer for a
/// custom ACME endpoint.
#[must_use]
pub fn acme_directory_ca_profile(directory_url: &str) -> Option<&'static str> {
    match normalize_directory_url(directory_url)?.as_str() {
        LETS_ENCRYPT_PRODUCTION_DIRECTORY => Some(CA_PROFILE_LETS_ENCRYPT_PRODUCTION),
        LETS_ENCRYPT_STAGING_DIRECTORY => Some(CA_PROFILE_LETS_ENCRYPT_STAGING),
        _ => None,
    }
}

/// Longest directory URL considered, matching `AcmeConfig`'s own ceiling.
const MAX_DIRECTORY_URL_BYTES: usize = 2_048;

/// Normalizes a directory URL to `scheme://host[:port]/path` for table matching.
///
/// Only the scheme and host are case-folded. The path is left byte-exact: ACME
/// directory paths are case-sensitive (`/v2/DV90` is not `/v2/dv90`), so folding
/// the whole string would silently stop matching real directories.
///
/// A trailing `/` is removed, and a query string is preserved because it can
/// make a directory URL distinctive.
fn normalize_directory_url(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > MAX_DIRECTORY_URL_BYTES {
        return None;
    }
    let parsed = url::Url::parse(raw).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    let mut normalized = format!("{}://{host}", parsed.scheme().to_ascii_lowercase());
    if let Some(port) = parsed.port() {
        normalized.push_str(&format!(":{port}"));
    }
    normalized.push_str(parsed.path().trim_end_matches('/'));
    if let Some(query) = parsed.query() {
        normalized.push('?');
        normalized.push_str(query);
    }
    Some(normalized)
}

/// The two Let's Encrypt directory URLs, in the normalized form
/// `normalize_directory_url` produces, so the profile table and the wire
/// `caProfile` mapping below cannot drift apart.
/// Let's Encrypt production ACME directory URL.
pub const LETS_ENCRYPT_PRODUCTION_DIRECTORY: &str =
    "https://acme-v02.api.letsencrypt.org/directory";
/// Let's Encrypt staging ACME directory URL.
pub const LETS_ENCRYPT_STAGING_DIRECTORY: &str =
    "https://acme-staging-v02.api.letsencrypt.org/directory";

/// Wire-vocabulary `caProfile` values for the two Let's Encrypt directories,
/// as an issue request carries them. Mirrored here because this engine crate
/// sits below the wire-contract crate and must not depend on it.
/// Wire-vocabulary `caProfile` value for Let's Encrypt production.
pub const CA_PROFILE_LETS_ENCRYPT_PRODUCTION: &str = "LETS_ENCRYPT_PRODUCTION";
/// Wire-vocabulary `caProfile` value for Let's Encrypt staging.
pub const CA_PROFILE_LETS_ENCRYPT_STAGING: &str = "LETS_ENCRYPT_STAGING";

/// `(directory URL, profile)` pairs for the directories this engine can be
/// pointed at.
///
/// Every entry is a CA whose identity and capabilities are stated by the CA
/// itself or by the ACME client ecosystem's maintained server list. Guessing is
/// worse than not knowing: a wrong `issuer_domains` value authorizes the wrong
/// CA, whereas a missing table entry only degrades to "not evaluable".
const ACME_DIRECTORY_PROFILES: &[(&str, AcmeDirectoryProfile)] = &[
    // https://letsencrypt.org/docs/certificate-compatibility/ and the
    // `caaIdentities` field of both directories' metadata.
    (
        LETS_ENCRYPT_PRODUCTION_DIRECTORY,
        AcmeDirectoryProfile {
            issuer_domains: &["letsencrypt.org"],
            supports_wildcard: true,
            supports_multi_domain: true,
        },
    ),
    (
        LETS_ENCRYPT_STAGING_DIRECTORY,
        AcmeDirectoryProfile {
            issuer_domains: &["letsencrypt.org"],
            supports_wildcard: true,
            supports_multi_domain: true,
        },
    ),
    // https://developers.google.com/trust-services/acme — the production
    // directory's `meta.caaIdentities` is exactly `["pki.goog"]`.
    (
        "https://dv.acme-v02.api.pki.goog/directory",
        AcmeDirectoryProfile {
            issuer_domains: &["pki.goog"],
            supports_wildcard: true,
            supports_multi_domain: true,
        },
    ),
    (
        "https://dv.acme-v02.test-api.pki.goog/directory",
        AcmeDirectoryProfile {
            issuer_domains: &["pki.goog"],
            supports_wildcard: true,
            supports_multi_domain: true,
        },
    ),
    // ZeroSSL issues through Sectigo/Entrust infrastructure and recognizes the
    // whole family as itself; `zerossl.com` is deliberately NOT an identity.
    (
        "https://acme.zerossl.com/v2/DV90",
        AcmeDirectoryProfile {
            issuer_domains: &[
                "sectigo.com",
                "trust-provider.com",
                "usertrust.com",
                "comodoca.com",
                "comodo.com",
                "entrust.net",
                "affirmtrust.com",
            ],
            supports_wildcard: true,
            supports_multi_domain: true,
        },
    ),
    // Buypass explicitly does not support wildcard identifiers.
    (
        "https://api.buypass.com/acme/directory",
        AcmeDirectoryProfile {
            issuer_domains: &["buypass.com"],
            supports_wildcard: false,
            supports_multi_domain: true,
        },
    ),
    (
        "https://api.test4.buypass.no/acme/directory",
        AcmeDirectoryProfile {
            issuer_domains: &["buypass.com"],
            supports_wildcard: false,
            supports_multi_domain: true,
        },
    ),
    // SSL.com's ACME issuance is single-domain only.
    (
        "https://acme.ssl.com/sslcom-dv-ecc",
        AcmeDirectoryProfile {
            issuer_domains: &["ssl.com"],
            supports_wildcard: false,
            supports_multi_domain: false,
        },
    ),
    (
        "https://acme.ssl.com/sslcom-dv-rsa",
        AcmeDirectoryProfile {
            issuer_domains: &["ssl.com"],
            supports_wildcard: false,
            supports_multi_domain: false,
        },
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_directories_resolve_their_ca_profiles() {
        let lets_encrypt = acme_directory_profile(LETS_ENCRYPT_PRODUCTION_DIRECTORY);
        assert!(lets_encrypt.is_some());
        assert_eq!(
            lets_encrypt.map(|profile| profile.issuer_domains),
            Some(&["letsencrypt.org"][..])
        );
        assert_eq!(
            acme_directory_ca_profile(LETS_ENCRYPT_STAGING_DIRECTORY),
            Some(CA_PROFILE_LETS_ENCRYPT_STAGING)
        );
        assert!(acme_directory_profile("https://acme.zerossl.com/v2/DV90").is_some());
        assert!(acme_directory_profile("https://acme.ssl.com/sslcom-dv-ecc").is_some());
    }

    #[test]
    fn directory_matching_normalizes_host_but_not_path() {
        assert_eq!(
            acme_directory_ca_profile("HTTPS://ACME-V02.API.LETSENCRYPT.ORG/directory/"),
            Some(CA_PROFILE_LETS_ENCRYPT_PRODUCTION)
        );
        assert!(acme_directory_profile("https://acme.zerossl.com/v2/dv90").is_none());
        assert!(
            acme_directory_profile("https://acme-v02.api.letsencrypt.org.evil.test/directory")
                .is_none()
        );
        assert!(acme_directory_profile("https://letsencrypt.org").is_none());
        assert!(acme_directory_profile("not-a-url").is_none());
    }
}

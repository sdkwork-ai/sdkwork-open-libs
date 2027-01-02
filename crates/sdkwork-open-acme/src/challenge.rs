//! ACME challenge-method vocabulary and wildcard identifier classification.
//!
//! The wire tokens mirror the control-plane `challenge_method` values
//! (`AUTO` | `HTTP_01` | `DNS_01`). Challenge selection policy remains in the
//! consumer because it depends on deployment configuration; this module owns
//! the protocol vocabulary and identifier classification shared by every
//! caller.

use thiserror::Error;

/// Operator-declared challenge method (`AUTO` | `HTTP_01` | `DNS_01`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DeclaredChallengeMethod {
    /// Derive from the identifiers: HTTP-01 for exact names, DNS-01 for wildcards.
    #[default]
    Auto,
    /// Force HTTP-01. Wildcards are rejected: the CA cannot validate them this way.
    Http01,
    /// Force DNS-01. Requires a DNS account covering every identifier.
    Dns01,
}

/// The wire spelling of [`DeclaredChallengeMethod::Auto`].
pub const CHALLENGE_METHOD_AUTO: &str = "AUTO";
/// The wire spelling of [`DeclaredChallengeMethod::Http01`].
pub const CHALLENGE_METHOD_HTTP_01: &str = "HTTP_01";
/// The wire spelling of [`DeclaredChallengeMethod::Dns01`].
pub const CHALLENGE_METHOD_DNS_01: &str = "DNS_01";

/// Error for an unrecognized challenge-method wire token.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("invalid ACME challenge method `{value}`; expected AUTO, HTTP_01, or DNS_01")]
pub struct ChallengeMethodError {
    value: String,
}

impl ChallengeMethodError {
    /// Returns the unrecognized token after trimming and ASCII uppercasing.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl DeclaredChallengeMethod {
    /// Parses the control-plane vocabulary.
    ///
    /// Case-insensitive and surrounding whitespace is ignored so a TOML/env
    /// value never fails on cosmetics.
    ///
    /// # Errors
    ///
    /// Returns an error when the token is not `AUTO`, `HTTP_01`, or `DNS_01`.
    pub fn parse(raw: &str) -> Result<Self, ChallengeMethodError> {
        let normalized = raw.trim().to_ascii_uppercase();
        match normalized.as_str() {
            CHALLENGE_METHOD_AUTO => Ok(Self::Auto),
            CHALLENGE_METHOD_HTTP_01 => Ok(Self::Http01),
            CHALLENGE_METHOD_DNS_01 => Ok(Self::Dns01),
            _ => Err(ChallengeMethodError { value: normalized }),
        }
    }

    /// Returns the wire spelling of this method.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => CHALLENGE_METHOD_AUTO,
            Self::Http01 => CHALLENGE_METHOD_HTTP_01,
            Self::Dns01 => CHALLENGE_METHOD_DNS_01,
        }
    }
}

/// The challenge the issuer will actually use for one order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolvedChallenge {
    /// HTTP-01 validation.
    Http01,
    /// DNS-01 validation.
    Dns01,
}

impl ResolvedChallenge {
    /// Returns the wire spelling of this resolved challenge.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Http01 => "HTTP_01",
            Self::Dns01 => "DNS_01",
        }
    }
}

/// True when a hostname is a wildcard (`*.` in the leading label).
///
/// Tolerant of a leading dot and of ASCII case, and deliberately refuses to see
/// a mid-name `*` as a wildcard: `a.*.example.com` is not a name any CA will
/// issue.
#[must_use]
pub fn is_wildcard_identifier(hostname: &str) -> bool {
    hostname
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase()
        .starts_with("*.")
}

/// True when any identifier in the order is a wildcard.
#[must_use]
pub fn contains_wildcard_identifier(hostnames: &[String]) -> bool {
    hostnames
        .iter()
        .any(|hostname| is_wildcard_identifier(hostname))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_method_parses_the_control_plane_vocabulary() {
        assert_eq!(
            DeclaredChallengeMethod::parse("AUTO"),
            Ok(DeclaredChallengeMethod::Auto)
        );
        assert_eq!(
            DeclaredChallengeMethod::parse(" http_01 "),
            Ok(DeclaredChallengeMethod::Http01)
        );
        assert_eq!(
            DeclaredChallengeMethod::parse("dns_01"),
            Ok(DeclaredChallengeMethod::Dns01)
        );
        assert!(DeclaredChallengeMethod::parse("TLS_ALPN_01").is_err());
        assert_eq!(DeclaredChallengeMethod::default().as_str(), "AUTO");
    }

    #[test]
    fn challenge_method_error_reports_the_normalized_token() {
        let error = DeclaredChallengeMethod::parse(" tls_alpn_01 ").err();
        assert!(error.is_some_and(|error| error.value() == "TLS_ALPN_01"));
        assert!(DeclaredChallengeMethod::parse("AUTO").is_ok());
    }

    #[test]
    fn wildcard_detection_matches_the_engine_identifier_rules() {
        assert!(contains_wildcard_identifier(&["*.example.com".to_string()]));
        assert!(contains_wildcard_identifier(&["*.EXAMPLE.COM".to_string()]));
        assert!(contains_wildcard_identifier(
            &["*.example.com.".to_string()]
        ));
        assert!(contains_wildcard_identifier(
            &[".*.example.com".to_string()]
        ));
        assert!(!contains_wildcard_identifier(&["example.com".to_string()]));
        assert!(!contains_wildcard_identifier(&[
            "a.*.example.com".to_string()
        ]));
        assert!(!contains_wildcard_identifier(&["*".to_string()]));
        assert!(!contains_wildcard_identifier(&[]));
    }

    #[test]
    fn resolved_challenge_wire_spellings_are_stable() {
        assert_eq!(ResolvedChallenge::Http01.as_str(), "HTTP_01");
        assert_eq!(ResolvedChallenge::Dns01.as_str(), "DNS_01");
    }
}

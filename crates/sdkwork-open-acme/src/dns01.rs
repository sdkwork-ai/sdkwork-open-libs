//! ACME DNS-01 challenge record derivation (RFC 8555 §8.4).
//!
//! The challenge record is derived from the identifier: the label
//! `_acme-challenge` is prepended to the identifier with any leading `*.`
//! removed. A wildcard therefore shares one record name with its apex while
//! carrying a different TXT value (RFC 8555 §8.1 base64url digest).

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

/// The reserved ACME DNS-01 record label.
pub const ACME_CHALLENGE_LABEL: &str = "_acme-challenge";

const MAX_HOSTNAME_BYTES: usize = 253;
const MAX_LABEL_BYTES: usize = 63;

/// Normalizes an identifier and returns the DNS-01 record name it authorizes.
///
/// `example.com` and `*.example.com` both map to
/// `_acme-challenge.example.com`; any other `*` position is rejected because
/// ACME only ever authorizes a single leading label.
///
/// # Errors
///
/// Returns a validation message when the identifier is not a usable DNS name.
pub fn dns01_record_name(hostname: &str) -> Result<String, String> {
    let base = normalized_identifier_base(hostname)?;
    Ok(format!("{ACME_CHALLENGE_LABEL}.{base}"))
}

/// Base64url-encodes a key-authorization digest into a TXT record value.
#[must_use]
pub fn dns01_txt_value(key_authorization_digest: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(key_authorization_digest)
}

/// Returns the record owner relative to a hosted zone apex.
///
/// Aliyun and DNSPod both address records as `(zone, relative owner)`, so the
/// absolute record name is reduced against the zone the operator configured
/// rather than against a guessed public suffix.
///
/// # Errors
///
/// Returns a validation message when either input is not a DNS name or the
/// record is not inside the zone.
pub fn dns_relative_record_name(record_name: &str, zone_apex: &str) -> Result<String, String> {
    let record = normalize_dns_name(record_name, "record name")?;
    let zone = normalize_dns_name(zone_apex, "zone apex")?;
    let relative = record
        .strip_suffix(&zone)
        .and_then(|prefix| prefix.strip_suffix('.'))
        .filter(|prefix| !prefix.is_empty());
    match relative {
        Some(relative) => Ok(relative.to_string()),
        None => Err(format!("record {record} is not inside zone {zone}")),
    }
}

/// Validates and canonicalizes a DNS name for use in a challenge record.
///
/// # Errors
///
/// Returns a validation message when the name is empty, exceeds the DNS length
/// limits, contains a wildcard, has an empty label, or uses characters outside
/// the ASCII DNS alphabet.
pub fn normalize_dns_name(raw: &str, subject: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        return Err(format!("{subject} must not be empty"));
    }
    let lowered = trimmed.to_ascii_lowercase();
    if lowered.len() > MAX_HOSTNAME_BYTES {
        return Err(format!("{subject} exceeds {MAX_HOSTNAME_BYTES} bytes"));
    }
    if lowered.contains('*') {
        return Err(format!("{subject} must not contain a wildcard label"));
    }
    for label in lowered.split('.') {
        if label.is_empty() {
            return Err(format!("{subject} contains an empty label"));
        }
        if label.len() > MAX_LABEL_BYTES {
            return Err(format!(
                "{subject} contains a label longer than {MAX_LABEL_BYTES} bytes"
            ));
        }
        if !label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(format!(
                "{subject} contains a character outside the ASCII DNS alphabet"
            ));
        }
    }
    if !lowered.contains('.') {
        return Err(format!("{subject} must be a fully qualified domain name"));
    }
    Ok(lowered)
}

/// Normalizes an identifier for DNS-01 by stripping one leading wildcard label.
///
/// # Errors
///
/// Returns a validation message when the name carries any other wildcard or is
/// not a usable DNS name.
pub fn normalized_identifier_base(hostname: &str) -> Result<String, String> {
    let trimmed = hostname.trim().trim_end_matches('.');
    let lowered = trimmed.to_ascii_lowercase();
    let base = lowered.strip_prefix("*.").unwrap_or(&lowered);
    if base.contains('*') {
        return Err("only a single leading wildcard label is authorized".to_string());
    }
    normalize_dns_name(base, "DNS-01 identifier")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcard_and_apex_share_one_record_name() {
        assert_eq!(
            dns01_record_name("*.example.com"),
            Ok("_acme-challenge.example.com".to_string())
        );
        assert_eq!(
            dns01_record_name("example.com"),
            Ok("_acme-challenge.example.com".to_string())
        );
        assert_eq!(
            dns01_record_name("Example.COM."),
            Ok("_acme-challenge.example.com".to_string())
        );
    }

    #[test]
    fn rejects_non_leading_or_multi_level_wildcards() {
        assert!(dns01_record_name("a.*.example.com").is_err());
        assert!(dns01_record_name("*.*.example.com").is_err());
    }

    #[test]
    fn rejects_names_that_are_not_usable_records() {
        assert!(dns01_record_name("").is_err());
        assert!(dns01_record_name("localhost").is_err());
        assert!(dns01_record_name("a..example.com").is_err());
        assert!(dns01_record_name("space name.example.com").is_err());
        let long_label = "a".repeat(64);
        assert!(dns01_record_name(&format!("{long_label}.example.com")).is_err());
    }

    #[test]
    fn relative_name_is_reduced_against_the_zone() {
        assert_eq!(
            dns_relative_record_name("_acme-challenge.example.com", "example.com"),
            Ok("_acme-challenge".to_string())
        );
        assert_eq!(
            dns_relative_record_name("_acme-challenge.sub.example.com", "sub.example.com"),
            Ok("_acme-challenge".to_string())
        );
        assert_eq!(
            dns_relative_record_name("_acme-challenge.sub.example.com", "example.com"),
            Ok("_acme-challenge.sub".to_string())
        );
    }

    #[test]
    fn relative_name_rejects_a_record_outside_the_zone() {
        assert!(dns_relative_record_name("_acme-challenge.other.com", "example.com").is_err());
        assert!(dns_relative_record_name("example.com", "example.com").is_err());
    }

    #[test]
    fn txt_value_is_unpadded_base64url() {
        let value = dns01_txt_value(&[0xff, 0xfe, 0xfd]);
        assert_eq!(value, "__79");
        assert!(!value.contains('='));
        assert!(!value.contains('+'));
        assert!(!value.contains('/'));
    }

    #[test]
    fn identifier_base_strips_only_one_leading_wildcard() {
        assert_eq!(
            normalized_identifier_base("*.Example.COM."),
            Ok("example.com".to_string())
        );
        assert!(normalized_identifier_base("a.*.example.com").is_err());
    }
}

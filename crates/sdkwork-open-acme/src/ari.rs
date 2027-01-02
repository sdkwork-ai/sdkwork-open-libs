//! ACME Renewal Information (ARI, RFC 9773) certificate identifier derivation.
//!
//! The CA identifies a certificate by the BASE64URL (unpadded) encoding of its
//! authority key identifier (AKI) extension `keyIdentifier` and its raw serial
//! number. `instant-acme` consumes these values but does not derive them from a
//! PEM leaf certificate, so this module owns that protocol mapping.

use std::borrow::Cow;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use thiserror::Error;
use x509_parser::extensions::ParsedExtension;
use x509_parser::pem::parse_x509_pem;

use crate::instant_acme::CertificateIdentifier;

/// Error deriving an RFC 9773 certificate identifier from a leaf certificate.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum CertificateIdentifierError {
    /// PEM parsing failed.
    #[error("parse certificate for ARI lookup: {0}")]
    InvalidPem(String),
    /// PEM block is not a `CERTIFICATE`.
    #[error("certificate for ARI lookup must be a PEM certificate")]
    NotCertificate,
    /// X.509 parsing failed.
    #[error("parse leaf certificate: {0}")]
    InvalidCertificate(String),
    /// Certificate has no authority key identifier extension.
    #[error("certificate has no authority key identifier extension")]
    MissingAuthorityKeyIdentifier,
}

/// Derives the RFC 9773 certificate identifier from a PEM leaf certificate.
///
/// # Errors
///
/// Returns an error when the PEM block is invalid or not a certificate, when
/// the X.509 certificate cannot be parsed, or when it has no AKI extension.
pub fn certificate_identifier_from_pem(
    cert_pem: &str,
) -> Result<CertificateIdentifier<'static>, CertificateIdentifierError> {
    let (_, pem) = parse_x509_pem(cert_pem.as_bytes())
        .map_err(|error| CertificateIdentifierError::InvalidPem(error.to_string()))?;
    if pem.label != "CERTIFICATE" {
        return Err(CertificateIdentifierError::NotCertificate);
    }
    let cert = pem
        .parse_x509()
        .map_err(|error| CertificateIdentifierError::InvalidCertificate(error.to_string()))?;
    let authority_key_identifier = cert
        .extensions()
        .iter()
        .find_map(|extension| match extension.parsed_extension() {
            ParsedExtension::AuthorityKeyIdentifier(identifier) => {
                identifier.key_identifier.clone()
            }
            _ => None,
        })
        .ok_or(CertificateIdentifierError::MissingAuthorityKeyIdentifier)?;
    Ok(certificate_identifier_from_parts(
        authority_key_identifier.0,
        cert.raw_serial(),
    ))
}

/// Encodes an RFC 9773 certificate identifier from raw AKI and serial bytes.
#[must_use]
pub fn certificate_identifier_from_parts(
    authority_key_identifier: &[u8],
    serial: &[u8],
) -> CertificateIdentifier<'static> {
    CertificateIdentifier {
        authority_key_identifier: Cow::Owned(URL_SAFE_NO_PAD.encode(authority_key_identifier)),
        serial: Cow::Owned(URL_SAFE_NO_PAD.encode(serial)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_identifier_parts_with_unpadded_url_safe_base64() {
        let identifier = certificate_identifier_from_parts(&[0x01, 0x02], &[0xab, 0xcd]);
        assert_eq!(identifier.authority_key_identifier.as_ref(), "AQI");
        assert_eq!(identifier.serial.as_ref(), "q80");
        assert!(!identifier.authority_key_identifier.contains('='));
    }

    #[test]
    fn rejects_invalid_and_non_certificate_pem_blocks() {
        assert!(matches!(
            certificate_identifier_from_pem("not a certificate"),
            Err(CertificateIdentifierError::InvalidPem(_))
        ));
        let wrong_label = "-----BEGIN PUBLIC KEY-----\nAA==\n-----END PUBLIC KEY-----\n";
        assert!(matches!(
            certificate_identifier_from_pem(wrong_label),
            Err(CertificateIdentifierError::NotCertificate)
        ));
    }
}

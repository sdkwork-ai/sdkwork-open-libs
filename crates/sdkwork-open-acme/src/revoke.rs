//! ACME certificate revocation reason vocabulary.

use crate::instant_acme::RevocationReason;

/// Revocation reasons accepted by the control plane (RFC 5280 §5.3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CertificateRevocationReason {
    /// Key compromise (`keyCompromise`).
    KeyCompromise,
    /// Affiliation changed (`affiliationChanged`).
    AffiliationChanged,
    /// Certificate superseded (`superseded`).
    Superseded,
    /// Cessation of operation (`cessationOfOperation`).
    CessationOfOperation,
    /// Privilege withdrawn (`privilegeWithdrawn`).
    PrivilegeWithdrawn,
}

impl CertificateRevocationReason {
    /// Returns the RFC 5280 stable wire token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::KeyCompromise => "keyCompromise",
            Self::AffiliationChanged => "affiliationChanged",
            Self::Superseded => "superseded",
            Self::CessationOfOperation => "cessationOfOperation",
            Self::PrivilegeWithdrawn => "privilegeWithdrawn",
        }
    }

    /// Parses an RFC 5280 stable wire token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "keyCompromise" => Some(Self::KeyCompromise),
            "affiliationChanged" => Some(Self::AffiliationChanged),
            "superseded" => Some(Self::Superseded),
            "cessationOfOperation" => Some(Self::CessationOfOperation),
            "privilegeWithdrawn" => Some(Self::PrivilegeWithdrawn),
            _ => None,
        }
    }
}

impl From<CertificateRevocationReason> for RevocationReason {
    fn from(reason: CertificateRevocationReason) -> Self {
        match reason {
            CertificateRevocationReason::KeyCompromise => Self::KeyCompromise,
            CertificateRevocationReason::AffiliationChanged => Self::AffiliationChanged,
            CertificateRevocationReason::Superseded => Self::Superseded,
            CertificateRevocationReason::CessationOfOperation => Self::CessationOfOperation,
            CertificateRevocationReason::PrivilegeWithdrawn => Self::PrivilegeWithdrawn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revocation_reason_round_trips_stable_tokens() {
        for reason in [
            CertificateRevocationReason::KeyCompromise,
            CertificateRevocationReason::AffiliationChanged,
            CertificateRevocationReason::Superseded,
            CertificateRevocationReason::CessationOfOperation,
            CertificateRevocationReason::PrivilegeWithdrawn,
        ] {
            assert_eq!(
                CertificateRevocationReason::parse(reason.as_str()),
                Some(reason)
            );
        }
        assert!(CertificateRevocationReason::parse("unspecified").is_none());
        assert!(CertificateRevocationReason::parse("").is_none());
    }
}

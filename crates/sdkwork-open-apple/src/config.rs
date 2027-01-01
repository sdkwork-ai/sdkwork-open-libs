//! Apple developer key configuration.

use std::fmt;

/// Apple developer team/key credentials.
#[derive(Clone)]
pub struct AppleKey {
    /// Apple developer team id (`iss`).
    pub team_id: String,
    /// Key id (`kid`).
    pub key_id: String,
    /// Private key in PKCS#8 PEM (`.p8`).
    pub private_key_pem: String,
}

impl fmt::Debug for AppleKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppleKey")
            .field("team_id", &self.team_id)
            .field("key_id", &self.key_id)
            .finish_non_exhaustive()
    }
}

impl AppleKey {
    /// Creates Apple key credentials.
    #[must_use]
    pub fn new(
        team_id: impl Into<String>,
        key_id: impl Into<String>,
        private_key_pem: impl Into<String>,
    ) -> Self {
        Self {
            team_id: team_id.into(),
            key_id: key_id.into(),
            private_key_pem: private_key_pem.into(),
        }
    }
}

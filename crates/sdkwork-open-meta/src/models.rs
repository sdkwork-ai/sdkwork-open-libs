//! Meta OAuth token model.

use serde::{Deserialize, Serialize};

/// Meta OAuth access token.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MetaToken {
    /// Access token.
    #[serde(default)]
    pub access_token: String,
    /// Token type.
    #[serde(default)]
    pub token_type: Option<String>,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: Option<i64>,
}

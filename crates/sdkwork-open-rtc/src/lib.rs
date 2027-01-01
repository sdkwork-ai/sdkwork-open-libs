//! Provider-neutral real-time audio/video capability contracts.

#![warn(missing_docs)]

use async_trait::async_trait;
use sdkwork_open_core::Result;
use serde::{Deserialize, Serialize};

/// Role a user takes in a real-time room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RtcRole {
    /// Publisher/host role.
    Host,
    /// Audience/guest role.
    #[default]
    Audience,
}

/// Token issuance request.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RtcTokenRequest {
    /// Room / channel id.
    pub channel: String,
    /// Stable user id inside the room.
    pub user_id: String,
    /// Room role.
    pub role: RtcRole,
    /// Requested lifetime in seconds.
    pub ttl_seconds: u64,
}

/// Issued real-time token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RtcToken {
    /// Provider token string.
    pub token: String,
    /// Unix expiry seconds.
    pub expires_at: u64,
    /// Room / channel id.
    pub channel: String,
    /// User id.
    pub user_id: String,
}

/// Provider-neutral RTC token issuer.
#[async_trait]
pub trait RtcTokenProvider: Send + Sync {
    /// Issues a token for one room/user; normalizes expiry and identity.
    async fn issue_token(&self, request: &RtcTokenRequest) -> Result<RtcToken>;
}

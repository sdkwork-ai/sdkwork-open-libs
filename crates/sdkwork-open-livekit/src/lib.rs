//! LiveKit real-time audio/video token adapter.

#![warn(missing_docs)]

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;

/// LiveKit RTC OpenAPI query request construction.
pub mod rtc_open_api;
/// LiveKit webhook signature verification.
pub mod webhook;
use base64::Engine as _;
use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{Error, Result};
use sdkwork_open_rtc::{RtcToken, RtcTokenProvider, RtcTokenRequest};
use sha2::Sha256;

/// LiveKit RTC JWT token client.
#[derive(Clone)]
pub struct LiveKitRtcClient {
    api_key: String,
    api_secret: String,
}

impl fmt::Debug for LiveKitRtcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LiveKitRtcClient")
            .field("api_key", &self.api_key)
            .finish_non_exhaustive()
    }
}

impl LiveKitRtcClient {
    /// Creates a LiveKit token client.
    #[must_use]
    pub fn new(api_key: impl Into<String>, api_secret: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            api_secret: api_secret.into(),
        }
    }
}

impl LiveKitRtcClient {
    /// Generates a LiveKit JWT with an explicit issue time and TTL.
    ///
    /// # Errors
    ///
    /// Returns configuration or input errors.
    pub fn generate_token(
        &self,
        room_name: &str,
        identity: &str,
        issued_at: u64,
        ttl_seconds: u64,
    ) -> Result<(String, u64)> {
        if room_name.trim().is_empty() || identity.trim().is_empty() {
            return Err(Error::InvalidInput(
                "LiveKit room and identity are required".to_string(),
            ));
        }
        let expires_at = issued_at.saturating_add(ttl_seconds);
        let header = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(
            serde_json::json!({ "alg": "HS256", "typ": "JWT" })
                .to_string()
                .as_bytes(),
        );
        let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(serde_json::json!({
            "iss": self.api_key, "sub": identity, "iat": issued_at, "nbf": issued_at, "exp": expires_at,
            "video": { "roomJoin": true, "room": room_name, "canPublish": true, "canSubscribe": true }
        }).to_string().as_bytes());
        let signing_input = format!("{header}.{payload}");
        let mut mac = Hmac::<Sha256>::new_from_slice(self.api_secret.as_bytes())
            .map_err(|_| Error::Config("invalid LiveKit API secret".to_string()))?;
        mac.update(signing_input.as_bytes());
        let signature =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        Ok((format!("{signing_input}.{signature}"), expires_at))
    }

    /// Generates a LiveKit server API admin JWT with an explicit issue time and TTL.
    ///
    /// # Errors
    ///
    /// Returns configuration errors when the API key or secret is empty or the
    /// HMAC key is invalid.
    pub fn generate_api_token(&self, issued_at: u64, ttl_seconds: u64) -> Result<(String, u64)> {
        if self.api_key.trim().is_empty() || self.api_secret.trim().is_empty() {
            return Err(Error::Config(
                "LiveKit API key and secret are required".to_string(),
            ));
        }
        let expires_at = issued_at.saturating_add(ttl_seconds);
        let header = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(
            serde_json::json!({ "alg": "HS256", "typ": "JWT" })
                .to_string()
                .as_bytes(),
        );
        let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(
            serde_json::json!({
                "iss": self.api_key,
                "nbf": issued_at,
                "exp": expires_at,
                "video": { "roomAdmin": true, "roomList": true }
            })
            .to_string()
            .as_bytes(),
        );
        let signing_input = format!("{header}.{payload}");
        let mut mac = Hmac::<Sha256>::new_from_slice(self.api_secret.as_bytes())
            .map_err(|_| Error::Config("invalid LiveKit API secret".to_string()))?;
        mac.update(signing_input.as_bytes());
        let signature =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        Ok((format!("{signing_input}.{signature}"), expires_at))
    }
}

#[async_trait]
impl RtcTokenProvider for LiveKitRtcClient {
    async fn issue_token(&self, request: &RtcTokenRequest) -> Result<RtcToken> {
        if request.channel.trim().is_empty() || request.user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "LiveKit room and identity are required".to_string(),
            ));
        }
        let issued_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let expires_at = issued_at.saturating_add(request.ttl_seconds);
        let header = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(
            serde_json::json!({ "alg": "HS256", "typ": "JWT" })
                .to_string()
                .as_bytes(),
        );
        let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(serde_json::json!({
            "iss": self.api_key, "sub": request.user_id, "iat": issued_at, "nbf": issued_at, "exp": expires_at,
            "video": { "roomJoin": true, "room": request.channel, "canPublish": true, "canSubscribe": true }
        }).to_string().as_bytes());
        let signing_input = format!("{header}.{payload}");
        let mut mac = Hmac::<Sha256>::new_from_slice(self.api_secret.as_bytes())
            .map_err(|_| Error::Config("invalid LiveKit API secret".to_string()))?;
        mac.update(signing_input.as_bytes());
        let signature =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        Ok(RtcToken {
            token: format!("{signing_input}.{signature}"),
            expires_at,
            channel: request.channel.clone(),
            user_id: request.user_id.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_rtc::RtcRole;

    #[tokio::test]
    async fn issues_a_livekit_token() {
        let client = LiveKitRtcClient::new("key", "secret");
        let request = RtcTokenRequest {
            channel: "room-1".into(),
            user_id: "user-1".into(),
            role: RtcRole::Host,
            ttl_seconds: 3600,
        };
        let token = client.issue_token(&request).await.expect("token");
        assert_eq!(token.token.split('.').count(), 3);
        assert_eq!(token.channel, "room-1");
    }
}

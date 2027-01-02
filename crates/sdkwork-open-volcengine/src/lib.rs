//! Volcengine RTC token and cloud platform foundation.

#![warn(missing_docs)]

use std::fmt;

use async_trait::async_trait;
use base64::Engine as _;
use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{Error, Result};
use sdkwork_open_rtc::{RtcToken, RtcTokenProvider, RtcTokenRequest};
use sha2::Sha256;

/// Volcengine RTC OpenAPI request construction and signing.
/// Volcengine VikingDB knowledge request and response helpers.
pub mod knowledge;
pub mod rtc_open_api;
/// Volcengine Speech TTS HTTP client.
pub mod tts;

/// Volcengine RTC API endpoint.
pub const VOLCENGINE_RTC_ENDPOINT: &str = "https://rtc.volcengineapi.com";
/// Volcengine RTC API host.
pub const VOLCENGINE_RTC_HOST: &str = "rtc.volcengineapi.com";

const TOKEN_VERSION: &str = "001";

/// Volcengine RTC token client.
#[derive(Clone)]
pub struct VolcengineRtcClient {
    app_id: String,
    app_key: String,
}

impl fmt::Debug for VolcengineRtcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VolcengineRtcClient")
            .field("app_id", &self.app_id)
            .finish_non_exhaustive()
    }
}

impl VolcengineRtcClient {
    /// Creates a Volcengine RTC token client.
    #[must_use]
    pub fn new(app_id: impl Into<String>, app_key: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            app_key: app_key.into(),
        }
    }
    /// Generates a Volcengine RTC token with an explicit issue time and TTL.
    ///
    /// # Errors
    ///
    /// Returns configuration or input errors.
    pub fn generate_token(
        &self,
        room_id: &str,
        user_id: &str,
        issued_at: u32,
        ttl_seconds: u32,
    ) -> Result<(String, u32)> {
        if room_id.trim().is_empty() || user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Volcengine RTC room and user id are required".to_string(),
            ));
        }
        let expire_at = issued_at.saturating_add(ttl_seconds);
        let seed = format!("{}:{}:{}:{}", self.app_id, room_id, user_id, issued_at);
        let mut hash = 0x811c_9dc5_u32;
        for byte in seed.bytes() {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(16_777_619);
        }
        let mut message = Vec::new();
        message.extend_from_slice(&hash.to_le_bytes());
        message.extend_from_slice(&issued_at.to_le_bytes());
        message.extend_from_slice(&expire_at.to_le_bytes());
        fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
            let len = u16::try_from(bytes.len())
                .map_err(|_| Error::InvalidInput("Volcengine RTC field is too long".to_string()))?;
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(bytes);
            Ok(())
        }
        put_bytes(&mut message, room_id.as_bytes())?;
        put_bytes(&mut message, user_id.as_bytes())?;
        let privileges: [(u16, u32); 5] = [
            (0, expire_at),
            (1, expire_at),
            (2, expire_at),
            (3, expire_at),
            (4, expire_at),
        ];
        message.extend_from_slice(&u16::try_from(privileges.len()).unwrap_or(0).to_le_bytes());
        for (privilege, expiry) in privileges {
            message.extend_from_slice(&privilege.to_le_bytes());
            message.extend_from_slice(&expiry.to_le_bytes());
        }
        let mut mac = Hmac::<Sha256>::new_from_slice(self.app_key.as_bytes())
            .map_err(|_| Error::Config("invalid Volcengine RTC app key".to_string()))?;
        mac.update(&message);
        let signature = mac.finalize().into_bytes();
        let mut content = Vec::new();
        content.extend_from_slice(&message);
        content.extend_from_slice(&signature);
        let encoded = base64::engine::general_purpose::STANDARD.encode(content);
        Ok((
            format!("{TOKEN_VERSION}{}{encoded}", self.app_id),
            expire_at,
        ))
    }
}

#[async_trait]
impl RtcTokenProvider for VolcengineRtcClient {
    async fn issue_token(&self, request: &RtcTokenRequest) -> Result<RtcToken> {
        let issued_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let issued_at = u32::try_from(issued_at).unwrap_or(u32::MAX);
        let ttl = u32::try_from(request.ttl_seconds).unwrap_or(3600);
        let (token, expires_at) =
            self.generate_token(&request.channel, &request.user_id, issued_at, ttl)?;
        Ok(RtcToken {
            token,
            expires_at: u64::from(expires_at),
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
    async fn issues_a_volcengine_token() {
        let client = VolcengineRtcClient::new("app-id", "app-key");
        let request = RtcTokenRequest {
            channel: "room-1".into(),
            user_id: "user-1".into(),
            role: RtcRole::Host,
            ttl_seconds: 3600,
        };
        let token = client.issue_token(&request).await.expect("token");
        assert!(token.token.starts_with("001"));
        assert!(token.expires_at > 0);
    }
}

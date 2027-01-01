//! Agora real-time audio/video token adapter.

#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;

/// Agora RTC OpenAPI query request construction.
pub mod rtc_open_api;
use base64::Engine as _;
use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{Error, Result};
use sdkwork_open_rtc::{RtcToken, RtcTokenProvider, RtcTokenRequest};
use sha2::Sha256;

const VERSION: &str = "006";

/// Agora RTC token client.
#[derive(Clone)]
pub struct AgoraRtcClient {
    app_id: String,
    app_certificate: String,
}

impl fmt::Debug for AgoraRtcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AgoraRtcClient")
            .field("app_id", &self.app_id)
            .finish_non_exhaustive()
    }
}

impl AgoraRtcClient {
    /// Creates an Agora token client.
    #[must_use]
    pub fn new(app_id: impl Into<String>, app_certificate: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            app_certificate: app_certificate.into(),
        }
    }
    fn pack_string(value: &str) -> Result<Vec<u8>> {
        let length = u16::try_from(value.len())
            .map_err(|_| Error::InvalidInput("Agora field is too long".to_string()))?;
        let mut buffer = length.to_le_bytes().to_vec();
        buffer.extend_from_slice(value.as_bytes());
        Ok(buffer)
    }
    fn pack_bytes(value: &[u8]) -> Result<Vec<u8>> {
        let length = u16::try_from(value.len())
            .map_err(|_| Error::InvalidInput("Agora field is too long".to_string()))?;
        let mut buffer = length.to_le_bytes().to_vec();
        buffer.extend_from_slice(value);
        Ok(buffer)
    }
}

impl AgoraRtcClient {
    /// Generates an Agora RTC token with an explicit issue time and TTL.
    ///
    /// # Errors
    ///
    /// Returns configuration or input errors.
    pub fn generate_token(
        &self,
        channel: &str,
        user_id: &str,
        issued_at: u32,
        ttl_seconds: u32,
    ) -> Result<(String, u32)> {
        if channel.trim().is_empty() || user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Agora channel and user id are required".to_string(),
            ));
        }
        let expire_at = issued_at.saturating_add(ttl_seconds);
        let seed = format!("{}:{}:{}:{}", self.app_id, channel, user_id, issued_at);
        let salt = seed.bytes().fold(1_u32, |acc, byte| {
            acc.wrapping_mul(31).wrapping_add(u32::from(byte))
        }) % 99_999_999
            + 1;
        let privileges: BTreeMap<u16, u32> = [
            (1_u16, expire_at),
            (2, expire_at),
            (3, expire_at),
            (4, expire_at),
        ]
        .into_iter()
        .collect();
        let mut message = Vec::new();
        message.extend_from_slice(&salt.to_le_bytes());
        message.extend_from_slice(&expire_at.to_le_bytes());
        message.extend_from_slice(&u16::try_from(privileges.len()).unwrap_or(0).to_le_bytes());
        for (key, value) in &privileges {
            message.extend_from_slice(&key.to_le_bytes());
            message.extend_from_slice(&value.to_le_bytes());
        }
        let mut content = Vec::new();
        content.extend_from_slice(&Self::pack_string(&self.app_id)?);
        content.extend_from_slice(&Self::pack_string(channel)?);
        content.extend_from_slice(&Self::pack_string(user_id)?);
        content.extend_from_slice(&Self::pack_bytes(&message)?);
        let mut mac = Hmac::<Sha256>::new_from_slice(self.app_certificate.as_bytes())
            .map_err(|_| Error::Config("invalid Agora app certificate".to_string()))?;
        mac.update(&content);
        content.extend_from_slice(&mac.finalize().into_bytes());
        let encoded = base64::engine::general_purpose::STANDARD.encode(&content);
        let padded = if self.app_id.len() >= 32 {
            self.app_id.chars().take(32).collect::<String>()
        } else {
            format!("{:<32}", self.app_id)
        };
        Ok((format!("{VERSION}{padded}{encoded}"), expire_at))
    }
}

#[async_trait]
impl RtcTokenProvider for AgoraRtcClient {
    async fn issue_token(&self, request: &RtcTokenRequest) -> Result<RtcToken> {
        if request.channel.trim().is_empty() || request.user_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Agora channel and user id are required".to_string(),
            ));
        }
        let issued_at = u32::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|value| value.as_secs())
                .unwrap_or(0),
        )
        .unwrap_or(u32::MAX);
        let ttl = u32::try_from(request.ttl_seconds).unwrap_or(3600);
        let expire_at = issued_at.saturating_add(ttl);
        let seed = format!(
            "{}:{}:{}:{}",
            self.app_id, request.channel, request.user_id, issued_at
        );
        let salt = seed.bytes().fold(1_u32, |acc, byte| {
            acc.wrapping_mul(31).wrapping_add(u32::from(byte))
        }) % 99_999_999
            + 1;
        let privileges: BTreeMap<u16, u32> = [
            (1_u16, expire_at),
            (2, expire_at),
            (3, expire_at),
            (4, expire_at),
        ]
        .into_iter()
        .collect();
        let mut message = Vec::new();
        message.extend_from_slice(&salt.to_le_bytes());
        message.extend_from_slice(&expire_at.to_le_bytes());
        message.extend_from_slice(&u16::try_from(privileges.len()).unwrap_or(0).to_le_bytes());
        for (key, value) in &privileges {
            message.extend_from_slice(&key.to_le_bytes());
            message.extend_from_slice(&value.to_le_bytes());
        }
        let mut content = Vec::new();
        content.extend_from_slice(&Self::pack_string(&self.app_id)?);
        content.extend_from_slice(&Self::pack_string(&request.channel)?);
        content.extend_from_slice(&Self::pack_string(&request.user_id)?);
        content.extend_from_slice(&Self::pack_bytes(&message)?);
        let mut mac = Hmac::<Sha256>::new_from_slice(self.app_certificate.as_bytes())
            .map_err(|_| Error::Config("invalid Agora app certificate".to_string()))?;
        mac.update(&content);
        content.extend_from_slice(&mac.finalize().into_bytes());
        let encoded = base64::engine::general_purpose::STANDARD.encode(&content);
        let padded = if self.app_id.len() >= 32 {
            self.app_id.chars().take(32).collect::<String>()
        } else {
            format!("{:<32}", self.app_id)
        };
        Ok(RtcToken {
            token: format!("{VERSION}{padded}{encoded}"),
            expires_at: u64::from(expire_at),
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
    async fn issues_an_agora_token() {
        let client = AgoraRtcClient::new("app-id", "certificate");
        let request = RtcTokenRequest {
            channel: "room-1".into(),
            user_id: "user-1".into(),
            role: RtcRole::Host,
            ttl_seconds: 3600,
        };
        let token = client.issue_token(&request).await.expect("token");
        assert!(token.token.starts_with("006"));
        assert!(token.expires_at > 0);
        assert_eq!(token.channel, "room-1");
    }
}

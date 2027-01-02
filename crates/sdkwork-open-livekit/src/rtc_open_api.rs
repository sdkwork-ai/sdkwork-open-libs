//! LiveKit RTC OpenAPI query request construction.

use sdkwork_open_core::{Error, Result};

use crate::LiveKitRtcClient;

/// Materialized RTC OpenAPI query request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivekitRtcOpenApiRequest {
    /// HTTP method.
    pub method: String,
    /// API endpoint URL.
    pub endpoint: String,
    /// Provider action identifier.
    pub action: String,
    /// Request headers.
    pub headers: Vec<(String, String)>,
    /// Query parameters in wire order.
    pub query: Vec<(String, String)>,
    /// Request body.
    pub body: String,
}

/// Configuration needed to construct one signed LiveKit RTC OpenAPI query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivekitRtcRequestConfig {
    /// API endpoint URL.
    pub endpoint: String,
    /// LiveKit API key (JWT issuer).
    pub api_key: String,
    /// LiveKit API secret used to sign the admin JWT.
    pub api_secret: String,
}

/// Parts of a LiveKit RTC provider query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LivekitRtcQuery {
    /// Provider action identifier.
    pub action: String,
    /// Optional room name.
    pub room_id: Option<String>,
    /// Optional provider session id.
    pub provider_session_id: Option<String>,
    /// Optional pagination cursor.
    pub cursor: Option<String>,
}

/// Builds one LiveKit RTC OpenAPI query request.
#[must_use]
pub fn build_request(
    endpoint: &str,
    action: &str,
    room_id: Option<&str>,
    provider_session_id: Option<&str>,
    cursor: Option<&str>,
) -> LivekitRtcOpenApiRequest {
    let mut query = Vec::new();
    if let Some(room_id) = room_id.filter(|value| !value.is_empty()) {
        query.push(("roomName".to_string(), room_id.to_string()));
    }
    if let Some(session_id) = provider_session_id.filter(|value| !value.is_empty()) {
        query.push(("providerSessionId".to_string(), session_id.to_string()));
    }
    if let Some(cursor) = cursor.filter(|value| !value.is_empty()) {
        query.push(("cursor".to_string(), cursor.to_string()));
    }
    LivekitRtcOpenApiRequest {
        method: "GET".into(),
        endpoint: endpoint.into(),
        action: action.into(),
        headers: vec![("Accept".into(), "application/json".into())],
        query,
        body: String::new(),
    }
}

/// Builds and authenticates one LiveKit RTC OpenAPI query request.
///
/// # Errors
///
/// Returns an input error when the endpoint, action, API key, or API secret is
/// empty.
pub fn build_signed_request(
    config: &LivekitRtcRequestConfig,
    query: &LivekitRtcQuery,
    issued_at: u64,
    ttl_seconds: u64,
) -> Result<LivekitRtcOpenApiRequest> {
    if config.endpoint.trim().is_empty() {
        return Err(Error::InvalidInput(
            "livekit rtc request requires an endpoint".into(),
        ));
    }
    if query.action.trim().is_empty() {
        return Err(Error::InvalidInput(
            "livekit rtc request requires an action".into(),
        ));
    }
    if config.api_key.trim().is_empty() || config.api_secret.trim().is_empty() {
        return Err(Error::InvalidInput(
            "livekit rtc request requires API key and secret".into(),
        ));
    }
    let (token, _) = LiveKitRtcClient::new(config.api_key.clone(), config.api_secret.clone())
        .generate_api_token(issued_at, ttl_seconds)?;
    let mut params = Vec::new();
    if let Some(room_id) = query
        .room_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        params.push(("roomName".to_string(), room_id.to_string()));
    }
    if let Some(session_id) = query
        .provider_session_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        params.push(("providerSessionId".to_string(), session_id.to_string()));
    }
    if let Some(cursor) = query.cursor.as_deref().filter(|value| !value.is_empty()) {
        params.push(("cursor".to_string(), cursor.to_string()));
    }
    Ok(LivekitRtcOpenApiRequest {
        method: "GET".into(),
        endpoint: config.endpoint.clone(),
        action: query.action.clone(),
        headers: vec![
            ("Accept".into(), "application/json".into()),
            ("Authorization".into(), format!("Bearer {token}")),
        ],
        query: params,
        body: String::new(),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn builds_livekit_query_parameters_in_order() {
        let request = build_request(
            "https://rtc.livekit.local/openapi",
            "livekit.channel.state.snapshot",
            Some("room-1"),
            Some("livekit:session-1"),
            Some("next-1"),
        );
        assert_eq!(request.method, "GET");
        assert_eq!(request.body, "");
        let names = request
            .query
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["roomName", "providerSessionId", "cursor"]);
    }

    #[test]
    fn builds_signed_livekit_query_with_bearer_admin_jwt() {
        let request = build_signed_request(
            &LivekitRtcRequestConfig {
                endpoint: "https://rtc.livekit.local".into(),
                api_key: "API_PROFILE_KEY".into(),
                api_secret: "API_PROFILE_SECRET".into(),
            },
            &LivekitRtcQuery {
                action: "livekit.RoomService.ListRooms".into(),
                room_id: Some("room-1".into()),
                provider_session_id: Some("livekit:session-1".into()),
                cursor: None,
            },
            1_800_000_000,
            300,
        )
        .expect("signed livekit request");
        let authorization = request
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .map(|(_, value)| value.clone())
            .expect("authorization header");
        let token = authorization
            .strip_prefix("Bearer ")
            .expect("bearer scheme");
        assert_eq!(token.split('.').count(), 3);
        assert!(!authorization.contains("API_PROFILE_SECRET"));
    }
}

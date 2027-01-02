//! Agora RTC OpenAPI query request construction.

use base64::Engine as _;
use sdkwork_open_core::{Error, Result};

/// Materialized RTC OpenAPI query request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgoraRtcOpenApiRequest {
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

/// Configuration needed to construct one signed Agora RTC OpenAPI query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgoraRtcRequestConfig {
    /// API endpoint URL.
    pub endpoint: String,
    /// Optional Agora App ID included as `appId`.
    pub app_id: Option<String>,
    /// Agora RESTful API customer id used for HTTP Basic authentication.
    pub customer_id: String,
    /// Agora RESTful API customer secret used for HTTP Basic authentication.
    pub customer_secret: String,
}

/// Parts of an Agora RTC provider query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgoraRtcQuery {
    /// Provider action identifier.
    pub action: String,
    /// Optional room/channel id.
    pub room_id: Option<String>,
    /// Optional provider session id.
    pub provider_session_id: Option<String>,
    /// Optional pagination cursor.
    pub cursor: Option<String>,
}

/// Builds one Agora RTC OpenAPI query request.
#[must_use]
pub fn build_request(
    endpoint: &str,
    action: &str,
    room_id: Option<&str>,
    provider_session_id: Option<&str>,
    cursor: Option<&str>,
) -> AgoraRtcOpenApiRequest {
    let mut query = Vec::new();
    if let Some(room_id) = room_id.filter(|value| !value.is_empty()) {
        query.push(("roomId".to_string(), room_id.to_string()));
    }
    if let Some(session_id) = provider_session_id.filter(|value| !value.is_empty()) {
        query.push(("providerSessionId".to_string(), session_id.to_string()));
    }
    if let Some(cursor) = cursor.filter(|value| !value.is_empty()) {
        query.push(("cursor".to_string(), cursor.to_string()));
    }
    AgoraRtcOpenApiRequest {
        method: "GET".into(),
        endpoint: endpoint.into(),
        action: action.into(),
        headers: vec![("Accept".into(), "application/json".into())],
        query,
        body: String::new(),
    }
}

/// Builds and authenticates one Agora RTC OpenAPI query request.
///
/// # Errors
///
/// Returns an input error when the endpoint, action, customer id, or customer
/// secret is empty.
pub fn build_signed_request(
    config: &AgoraRtcRequestConfig,
    query: &AgoraRtcQuery,
) -> Result<AgoraRtcOpenApiRequest> {
    if config.endpoint.trim().is_empty() {
        return Err(Error::InvalidInput(
            "agora rtc request requires an endpoint".into(),
        ));
    }
    if query.action.trim().is_empty() {
        return Err(Error::InvalidInput(
            "agora rtc request requires an action".into(),
        ));
    }
    if config.customer_id.trim().is_empty() || config.customer_secret.trim().is_empty() {
        return Err(Error::InvalidInput(
            "agora rtc request requires customer API credentials".into(),
        ));
    }
    let mut params = Vec::new();
    if let Some(app_id) = config
        .app_id
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        params.push(("appId".to_string(), app_id.to_string()));
    }
    if let Some(room_id) = query
        .room_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        params.push(("roomId".to_string(), room_id.to_string()));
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
    let basic = base64::engine::general_purpose::STANDARD
        .encode(format!("{}:{}", config.customer_id, config.customer_secret));
    Ok(AgoraRtcOpenApiRequest {
        method: "GET".into(),
        endpoint: config.endpoint.clone(),
        action: query.action.clone(),
        headers: vec![
            ("Accept".into(), "application/json".into()),
            ("Authorization".into(), format!("Basic {basic}")),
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
    fn builds_agora_query_parameters_in_order() {
        let request = build_request(
            "https://rtc.agora.local/openapi",
            "agora.channel.state.snapshot",
            Some("room-1"),
            Some("agora:session-1"),
            Some("next-1"),
        );
        assert_eq!(request.method, "GET");
        assert_eq!(request.body, "");
        let names = request
            .query
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["roomId", "providerSessionId", "cursor"]);
    }

    #[test]
    fn builds_signed_agora_query_with_app_id_and_basic_auth() {
        let request = build_signed_request(
            &AgoraRtcRequestConfig {
                endpoint: "https://rtc.agora.local/openapi".into(),
                app_id: Some("app-profile-1".into()),
                customer_id: "customer-id".into(),
                customer_secret: "customer-secret".into(),
            },
            &AgoraRtcQuery {
                action: "agora.channel.state.snapshot".into(),
                room_id: Some("room-1".into()),
                provider_session_id: Some("agora:session-1".into()),
                cursor: None,
            },
        )
        .expect("signed agora request");
        assert_eq!(request.query[0], ("appId".into(), "app-profile-1".into()));
        let authorization = request
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .map(|(_, value)| value.clone())
            .expect("authorization header");
        assert!(authorization.starts_with("Basic "));
        assert!(!authorization.contains("customer-secret"));
    }
}

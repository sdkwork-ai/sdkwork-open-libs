//! LiveKit RTC OpenAPI query request construction.

use sdkwork_open_core::{Error, Result};
use serde_json::Value as JsonValue;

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
    if let Some(room_id) = query.room_id.as_deref().filter(|value| !value.is_empty()) {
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

/// Request-id field paths used in LiveKit RTC response envelopes.
pub const LIVEKIT_RTC_REQUEST_ID_PATHS: &[&[&str]] = &[
    &["requestId"],
    &["request_id"],
    &["requestID"],
    &["traceId"],
];

/// LiveKit RTC provider error extracted from a response body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivekitRtcError {
    /// Provider error code when present.
    pub code: Option<String>,
    /// Provider error message when present.
    pub message: Option<String>,
}

fn rtc_result(body: &JsonValue) -> &JsonValue {
    body.get("data")
        .or_else(|| body.get("Data"))
        .or_else(|| body.get("result"))
        .or_else(|| body.get("Result"))
        .unwrap_or(body)
}

/// Extracts a LiveKit RTC provider error from a response body.
#[must_use]
pub fn parse_rtc_error(body: &JsonValue) -> Option<LivekitRtcError> {
    if let Some(error) = body.get("error").or_else(|| body.get("Error")) {
        if error.is_object() {
            return Some(LivekitRtcError {
                code: first_string_from_paths(
                    error,
                    &[&["code"], &["Code"], &["errorCode"], &["errCode"]],
                ),
                message: first_string_from_paths(
                    error,
                    &[&["message"], &["Message"], &["msg"], &["reason"]],
                ),
            });
        }
        if let Some(message) = json_scalar_string(error) {
            return Some(LivekitRtcError {
                code: None,
                message: Some(message),
            });
        }
    }
    let code = first_string_from_paths(body, &[&["code"], &["Code"], &["errorCode"]]);
    let message = first_string_from_paths(
        body,
        &[
            &["message"],
            &["Message"],
            &["msg"],
            &["reason"],
            &["detail"],
        ],
    );
    let code_is_error = code.as_deref().is_some_and(|code| {
        !matches!(
            code.trim().to_ascii_lowercase().as_str(),
            "0" | "200" | "ok" | "success"
        )
    });
    code_is_error.then_some(LivekitRtcError { code, message })
}

/// Extracts the request id from a LiveKit RTC response body.
#[must_use]
pub fn rtc_request_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(body, LIVEKIT_RTC_REQUEST_ID_PATHS)
}

/// Extracts the next page token/cursor from a LiveKit RTC response body.
#[must_use]
pub fn rtc_next_cursor(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        body,
        &[
            &["nextPageToken"],
            &["next_page_token"],
            &["nextCursor"],
            &["next_cursor"],
            &["nextToken"],
            &["cursor"],
            &["data", "nextCursor"],
            &["data", "nextPageToken"],
        ],
    )
}

/// Extracts online participant ids from a LiveKit RTC room response.
#[must_use]
pub fn rtc_room_online_user_ids(body: &JsonValue) -> Vec<String> {
    string_array_from_paths(
        rtc_result(body),
        &[
            &["participants"][..],
            &["Participants"][..],
            &["items"][..],
            &["users"][..],
        ],
    )
}

/// Extracts the online participant count, falling back to the participant id count.
#[must_use]
pub fn rtc_room_online_user_count(body: &JsonValue) -> Option<u64> {
    first_u64_from_paths(
        rtc_result(body),
        &[&["total"][..], &["count"][..], &["participantCount"][..]],
    )
    .or_else(|| {
        let ids = rtc_room_online_user_ids(body);
        (!ids.is_empty()).then_some(ids.len() as u64)
    })
}

/// Extracts whether a LiveKit RTC room exists.
///
/// When explicit existence fields are absent, a room id is matched against the
/// `rooms` list or the direct array payload LiveKit returns from `ListRooms`.
#[must_use]
pub fn rtc_room_exists(body: &JsonValue, room_id: Option<&str>) -> Option<bool> {
    let result = rtc_result(body);
    let room_matches = room_id.and_then(|room_id| {
        result
            .as_array()
            .or_else(|| result.get("rooms").and_then(JsonValue::as_array))
            .map(|rooms| {
                rooms.iter().any(|room| {
                    first_string_from_paths(room, &[&["name"], &["roomName"], &["sid"], &["id"]])
                        .as_deref()
                        == Some(room_id)
                })
            })
    });
    first_bool_from_paths(
        result,
        &[
            &["exists"][..],
            &["roomExists"][..],
            &["room", "exists"][..],
        ],
    )
    .or(room_matches)
}

/// Extracts the provider room status from a LiveKit RTC response.
#[must_use]
pub fn rtc_room_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["status"][..],
            &["state"][..],
            &["roomStatus"][..],
            &["room", "status"][..],
        ],
    )
}

/// Extracts the provider media-session status from a LiveKit RTC response.
#[must_use]
pub fn rtc_media_session_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["status"][..],
            &["state"][..],
            &["sessionStatus"][..],
            &["room", "status"][..],
        ],
    )
}

/// Extracts the cloud recording task id from a LiveKit RTC response.
#[must_use]
pub fn rtc_recording_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["egressId"][..],
            &["egress_id"][..],
            &["recordingId"][..],
            &["recording_id"][..],
            &["egressInfo", "egressId"][..],
            &["items", "0", "egressId"][..],
        ],
    )
}

/// Extracts the cloud recording task status from a LiveKit RTC response.
#[must_use]
pub fn rtc_recording_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["status"][..],
            &["state"][..],
            &["egressStatus"][..],
            &["egressInfo", "status"][..],
        ],
    )
}

/// Counts cloud recording artifacts in a LiveKit RTC response.
#[must_use]
pub fn rtc_recording_artifact_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["items"][..],
            &["egresses"][..],
            &["egressList"][..],
            &["artifacts"][..],
        ],
    )
}

/// Counts real-time quality samples in a LiveKit RTC response.
#[must_use]
pub fn rtc_quality_sample_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["samples"][..],
            &["qualitySamples"][..],
            &["metrics"][..],
            &["items"][..],
        ],
    )
}

fn get_path<'a>(value: &'a JsonValue, path: &[&str]) -> Option<&'a JsonValue> {
    let mut current = value;
    for segment in path {
        current = current
            .as_array()
            .and_then(|items| {
                segment
                    .parse::<usize>()
                    .ok()
                    .and_then(|index| items.get(index))
            })
            .or_else(|| current.get(*segment))?;
    }
    Some(current)
}

fn first_string_from_paths(value: &JsonValue, paths: &[&[&str]]) -> Option<String> {
    paths
        .iter()
        .filter_map(|path| get_path(value, path))
        .find_map(json_scalar_string)
}

fn json_scalar_string(value: &JsonValue) -> Option<String> {
    match value {
        JsonValue::String(value) => Some(value.trim().to_string()),
        JsonValue::Number(value) => Some(value.to_string()),
        JsonValue::Bool(value) => Some(value.to_string()),
        _ => None,
    }
    .filter(|value| !value.is_empty())
}

fn first_u64_from_paths(value: &JsonValue, paths: &[&[&str]]) -> Option<u64> {
    paths
        .iter()
        .filter_map(|path| get_path(value, path))
        .find_map(|value| {
            value
                .as_u64()
                .or_else(|| value.as_str().and_then(|value| value.parse::<u64>().ok()))
        })
}

fn first_bool_from_paths(value: &JsonValue, paths: &[&[&str]]) -> Option<bool> {
    paths
        .iter()
        .filter_map(|path| get_path(value, path))
        .find_map(|value| {
            value.as_bool().or_else(|| {
                value
                    .as_str()
                    .and_then(|value| match value.trim().to_ascii_lowercase().as_str() {
                        "true" | "1" | "yes" => Some(true),
                        "false" | "0" | "no" => Some(false),
                        _ => None,
                    })
            })
        })
}

fn first_array_len_from_paths(value: &JsonValue, paths: &[&[&str]]) -> Option<u64> {
    paths
        .iter()
        .filter_map(|path| get_path(value, path))
        .find_map(|value| value.as_array().map(|items| items.len() as u64))
}

fn string_array_from_paths(value: &JsonValue, paths: &[&[&str]]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| get_path(value, path))
        .find_map(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    json_scalar_string(item).or_else(|| {
                        first_string_from_paths(
                            item,
                            &[
                                &["UserId"][..],
                                &["UserID"][..],
                                &["Uid"][..],
                                &["uid"][..],
                                &["id"][..],
                                &["identity"][..],
                                &["participantId"][..],
                                &["UserName"][..],
                            ],
                        )
                    })
                })
                .collect()
        })
        .unwrap_or_default()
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

    #[test]
    fn parses_livekit_response_fields_errors_and_cursors() {
        let body = serde_json::json!({
            "data": {
                "requestId": "req-1",
                "nextPageToken": "cursor-2",
                "participants": [{"identity": "u1"}, {"identity": "u2"}],
                "total": "2",
                "exists": "true",
                "status": "active"
            }
        });
        assert!(parse_rtc_error(&body).is_none());
        assert_eq!(rtc_request_id(&body).as_deref(), Some("req-1"));
        assert_eq!(rtc_next_cursor(&body).as_deref(), Some("cursor-2"));
        assert_eq!(rtc_room_online_user_ids(&body), vec!["u1", "u2"]);
        assert_eq!(rtc_room_online_user_count(&body), Some(2));
        assert_eq!(rtc_room_exists(&body, None), Some(true));
        assert_eq!(rtc_room_status(&body).as_deref(), Some("active"));
        assert_eq!(rtc_media_session_status(&body).as_deref(), Some("active"));
        let rooms =
            serde_json::json!({"data": {"rooms": [{"name": "room-1"}, {"name": "room-2"}]}});
        assert_eq!(rtc_room_exists(&rooms, Some("room-2")), Some(true));
        assert_eq!(rtc_room_exists(&rooms, Some("room-3")), Some(false));
        let recording = serde_json::json!({"data": {"egressId": "eg-1", "egressStatus": "RUNNING", "items": [{}, {}]}});
        assert_eq!(rtc_recording_id(&recording).as_deref(), Some("eg-1"));
        assert_eq!(rtc_recording_status(&recording).as_deref(), Some("RUNNING"));
        assert_eq!(rtc_recording_artifact_count(&recording), Some(2));
        let quality = serde_json::json!({"result": {"qualitySamples": [{}, {}, {}]}});
        assert_eq!(rtc_quality_sample_count(&quality), Some(3));
        let error = serde_json::json!({"code": "500", "message": "oops"});
        let parsed = parse_rtc_error(&error);
        assert!(parsed.is_some());
        if let Some(parsed) = parsed {
            assert_eq!(parsed.code.as_deref(), Some("500"));
            assert_eq!(parsed.message.as_deref(), Some("oops"));
        }
        assert!(parse_rtc_error(&serde_json::json!({"code": "200"})).is_none());
    }
}

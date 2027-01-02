//! Agora RTC OpenAPI query request construction.

use base64::Engine as _;
use sdkwork_open_core::{Error, Result};
use serde_json::Value as JsonValue;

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
    if let Some(room_id) = query.room_id.as_deref().filter(|value| !value.is_empty()) {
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

/// Request-id field paths used in Agora RTC response envelopes.
pub const AGORA_RTC_REQUEST_ID_PATHS: &[&[&str]] = &[
    &["requestId"],
    &["request_id"],
    &["requestID"],
    &["traceId"],
    &["data", "requestId"],
];

/// Agora RTC provider error extracted from a response body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgoraRtcError {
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

/// Extracts an Agora RTC provider error from a response body.
#[must_use]
pub fn parse_rtc_error(body: &JsonValue) -> Option<AgoraRtcError> {
    if let Some(error) = body.get("error").or_else(|| body.get("Error")) {
        if error.is_object() {
            return Some(AgoraRtcError {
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
            return Some(AgoraRtcError {
                code: None,
                message: Some(message),
            });
        }
    }
    let code = first_string_from_paths(
        body,
        &[
            &["code"],
            &["Code"],
            &["errorCode"],
            &["errCode"],
            &["data", "code"],
        ],
    );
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
    let success_false = first_bool_from_paths(body, &[&["success"], &["ok"]]) == Some(false);
    let code_is_error = code.as_deref().is_some_and(|code| {
        !matches!(
            code.trim().to_ascii_lowercase().as_str(),
            "0" | "200" | "ok" | "success"
        )
    });
    (success_false || code_is_error).then_some(AgoraRtcError { code, message })
}

/// Extracts the request id from an Agora RTC response body.
#[must_use]
pub fn rtc_request_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(body, AGORA_RTC_REQUEST_ID_PATHS)
}

/// Extracts the next page token/cursor from an Agora RTC response body.
#[must_use]
pub fn rtc_next_cursor(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        body,
        &[
            &["nextCursor"],
            &["next_cursor"],
            &["nextToken"],
            &["nextPageToken"],
            &["cursor"],
            &["pageToken"],
            &["data", "nextCursor"],
            &["data", "nextToken"],
            &["result", "nextCursor"],
            &["result", "nextToken"],
        ],
    )
}

/// Extracts online participant ids from an Agora RTC room response.
#[must_use]
pub fn rtc_room_online_user_ids(body: &JsonValue) -> Vec<String> {
    string_array_from_paths(
        rtc_result(body),
        &[
            &["participants"][..],
            &["users"][..],
            &["onlineUsers"][..],
            &["online_users"][..],
            &["userList"][..],
        ],
    )
}

/// Extracts the online participant count, falling back to the participant id count.
#[must_use]
pub fn rtc_room_online_user_count(body: &JsonValue) -> Option<u64> {
    first_u64_from_paths(
        rtc_result(body),
        &[
            &["total"][..],
            &["totalCount"][..],
            &["count"][..],
            &["userCount"][..],
            &["onlineUserCount"][..],
        ],
    )
    .or_else(|| {
        let ids = rtc_room_online_user_ids(body);
        (!ids.is_empty()).then_some(ids.len() as u64)
    })
}

/// Extracts whether an Agora RTC room exists.
#[must_use]
pub fn rtc_room_exists(body: &JsonValue) -> Option<bool> {
    first_bool_from_paths(
        rtc_result(body),
        &[
            &["exists"][..],
            &["roomExists"][..],
            &["room", "exists"][..],
        ],
    )
}

/// Extracts the provider room status from an Agora RTC response.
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

/// Extracts the provider media-session status from an Agora RTC response.
#[must_use]
pub fn rtc_media_session_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["status"][..],
            &["state"][..],
            &["sessionStatus"][..],
            &["channelStatus"][..],
        ],
    )
}

/// Extracts the cloud recording task id from an Agora RTC response.
#[must_use]
pub fn rtc_recording_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["taskId"][..],
            &["recordingId"][..],
            &["resourceId"][..],
            &["sid"][..],
            &["id"][..],
        ],
    )
}

/// Extracts the cloud recording task status from an Agora RTC response.
#[must_use]
pub fn rtc_recording_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["status"][..],
            &["taskStatus"][..],
            &["recordingStatus"][..],
        ],
    )
}

/// Counts cloud recording artifacts in an Agora RTC response.
#[must_use]
pub fn rtc_recording_artifact_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["files"][..],
            &["recordFiles"][..],
            &["artifacts"][..],
            &["recordings"][..],
        ],
    )
}

/// Counts real-time quality samples in an Agora RTC response.
#[must_use]
pub fn rtc_quality_sample_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["samples"][..],
            &["metrics"][..],
            &["qualityMetrics"][..],
            &["data"][..],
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

    #[test]
    fn parses_agora_response_fields_errors_and_cursors() {
        let body = serde_json::json!({
            "data": {
                "requestId": "req-1",
                "nextCursor": "cursor-2",
                "participants": [{"uid": "u1"}, {"uid": "u2"}],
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
        assert_eq!(rtc_room_exists(&body), Some(true));
        assert_eq!(rtc_room_status(&body).as_deref(), Some("active"));
        assert_eq!(rtc_media_session_status(&body).as_deref(), Some("active"));
        let recording = serde_json::json!({"data": {"taskId": "rec-1", "taskStatus": "RUNNING", "files": [{}, {}]}});
        assert_eq!(rtc_recording_id(&recording).as_deref(), Some("rec-1"));
        assert_eq!(rtc_recording_status(&recording).as_deref(), Some("RUNNING"));
        assert_eq!(rtc_recording_artifact_count(&recording), Some(2));
        let quality = serde_json::json!({"result": {"samples": [{}, {}, {}]}});
        assert_eq!(rtc_quality_sample_count(&quality), Some(3));
        let error =
            serde_json::json!({"success": false, "error": {"code": "E1", "message": "bad"}});
        let parsed = parse_rtc_error(&error);
        assert!(parsed.is_some());
        if let Some(parsed) = parsed {
            assert_eq!(parsed.code.as_deref(), Some("E1"));
            assert_eq!(parsed.message.as_deref(), Some("bad"));
        }
        assert!(parse_rtc_error(&serde_json::json!({"code": "500", "message": "oops"})).is_some());
        assert!(parse_rtc_error(&serde_json::json!({"success": true, "code": "200"})).is_none());
    }
}

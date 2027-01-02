//! Alibaba Cloud RTC OpenAPI query request construction.

use sdkwork_open_core::{Error, Result};
use serde_json::Value as JsonValue;

use crate::{AliyunCredentials, signed_rpc_get_url};

/// Materialized RTC OpenAPI query request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliyunRtcOpenApiRequest {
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

/// Configuration needed to construct one signed Aliyun RTC OpenAPI query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliyunRtcRequestConfig {
    /// API endpoint URL.
    pub endpoint: String,
    /// Alibaba Cloud RTC API version.
    pub version: String,
    /// Alibaba Cloud region id.
    pub region: String,
    /// Alibaba Cloud AccessKey id.
    pub access_key_id: String,
    /// Alibaba Cloud AccessKey secret.
    pub access_key_secret: String,
}

/// Parts of an Aliyun RTC provider query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AliyunRtcQuery {
    /// Provider action identifier.
    pub action: String,
    /// Optional RTC application id.
    pub app_id: Option<String>,
    /// Optional channel id.
    pub room_id: Option<String>,
    /// Optional provider session id.
    pub provider_session_id: Option<String>,
    /// Optional pagination cursor.
    pub cursor: Option<String>,
}

/// Builds one Aliyun RTC OpenAPI query request.
#[must_use]
pub fn build_request(
    endpoint: &str,
    action: &str,
    region: &str,
    room_id: Option<&str>,
    provider_session_id: Option<&str>,
    cursor: Option<&str>,
) -> AliyunRtcOpenApiRequest {
    let mut query = vec![
        ("Action".to_string(), action.to_string()),
        ("RegionId".to_string(), region.to_string()),
    ];
    if let Some(room_id) = room_id.filter(|value| !value.is_empty()) {
        query.push(("ChannelId".to_string(), room_id.to_string()));
    }
    if let Some(session_id) = provider_session_id.filter(|value| !value.is_empty()) {
        query.push(("SessionId".to_string(), session_id.to_string()));
    }
    if let Some(cursor) = cursor.filter(|value| !value.is_empty()) {
        query.push(("NextToken".to_string(), cursor.to_string()));
    }
    AliyunRtcOpenApiRequest {
        method: "GET".into(),
        endpoint: endpoint.into(),
        action: action.into(),
        headers: vec![("Accept".into(), "application/json".into())],
        query,
        body: String::new(),
    }
}

/// Builds and signs one Aliyun RTC OpenAPI query request.
///
/// # Errors
///
/// Returns an input error when the endpoint, version, region, action, or
/// AccessKey credentials are empty.
#[allow(clippy::too_many_arguments)]
pub fn build_signed_request(
    config: &AliyunRtcRequestConfig,
    query: &AliyunRtcQuery,
    timestamp: &str,
    nonce: &str,
) -> Result<AliyunRtcOpenApiRequest> {
    if config.endpoint.trim().is_empty() {
        return Err(Error::InvalidInput(
            "aliyun rtc request requires an endpoint".into(),
        ));
    }
    if config.version.trim().is_empty() || config.region.trim().is_empty() {
        return Err(Error::InvalidInput(
            "aliyun rtc request requires a version and region".into(),
        ));
    }
    if query.action.trim().is_empty() {
        return Err(Error::InvalidInput(
            "aliyun rtc request requires an action".into(),
        ));
    }
    if config.access_key_id.trim().is_empty() || config.access_key_secret.trim().is_empty() {
        return Err(Error::InvalidInput(
            "aliyun rtc request requires AccessKey credentials".into(),
        ));
    }
    if timestamp.trim().is_empty() || nonce.trim().is_empty() {
        return Err(Error::InvalidInput(
            "aliyun rtc request requires a timestamp and nonce".into(),
        ));
    }
    let mut params = vec![("RegionId".to_string(), config.region.clone())];
    if let Some(app_id) = query
        .app_id
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        params.push(("AppId".to_string(), app_id.to_string()));
    }
    if let Some(room_id) = query.room_id.as_deref().filter(|value| !value.is_empty()) {
        params.push(("ChannelId".to_string(), room_id.to_string()));
    }
    if let Some(session_id) = query
        .provider_session_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        params.push(("SessionId".to_string(), session_id.to_string()));
    }
    if let Some(cursor) = query.cursor.as_deref().filter(|value| !value.is_empty()) {
        params.push(("NextToken".to_string(), cursor.to_string()));
    }
    let credentials = AliyunCredentials::new(
        config.access_key_id.clone(),
        config.access_key_secret.clone(),
    );
    let signed_url = signed_rpc_get_url(
        config.endpoint.as_str(),
        config.version.as_str(),
        &credentials,
        query.action.as_str(),
        params.as_slice(),
        timestamp,
        nonce,
    );
    let (endpoint, raw_query) = signed_url
        .split_once('?')
        .ok_or_else(|| Error::InvalidInput("aliyun rtc signed request missing query".into()))?;
    let query_pairs = raw_query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| match pair.split_once('=') {
            Some((key, value)) => Ok((key.to_string(), value.to_string())),
            None => Err(Error::InvalidInput(
                "aliyun rtc signed query pair is malformed".into(),
            )),
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(AliyunRtcOpenApiRequest {
        method: "GET".into(),
        endpoint: endpoint.trim_end_matches('/').to_string(),
        action: query.action.clone(),
        headers: vec![("Accept".into(), "application/json".into())],
        query: query_pairs,
        body: String::new(),
    })
}

/// Request-id field paths used in Aliyun RTC response envelopes.
pub const ALIYUN_RTC_REQUEST_ID_PATHS: &[&[&str]] = &[
    &["RequestId"],
    &["requestId"],
    &["RequestID"],
    &["TraceId"],
    &["traceId"],
    &["Data", "RequestId"],
];

/// Aliyun RTC provider error extracted from a response body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliyunRtcError {
    /// Provider error code when present.
    pub code: Option<String>,
    /// Provider error message when present.
    pub message: Option<String>,
}

fn rtc_result(body: &JsonValue) -> &JsonValue {
    body.get("Data")
        .or_else(|| body.get("data"))
        .or_else(|| body.get("Result"))
        .or_else(|| body.get("result"))
        .unwrap_or(body)
}

/// Extracts an Aliyun RTC provider error from a response body.
#[must_use]
pub fn parse_rtc_error(body: &JsonValue) -> Option<AliyunRtcError> {
    if let Some(error) = body.get("Error").or_else(|| body.get("error")) {
        if error.is_object() {
            return Some(AliyunRtcError {
                code: first_string_from_paths(
                    error,
                    &[&["Code"], &["code"], &["errorCode"], &["errCode"]],
                ),
                message: first_string_from_paths(
                    error,
                    &[&["Message"], &["message"], &["msg"], &["reason"]],
                ),
            });
        }
        if let Some(message) = json_scalar_string(error) {
            return Some(AliyunRtcError {
                code: None,
                message: Some(message),
            });
        }
    }
    let code = first_string_from_paths(
        body,
        &[
            &["Code"],
            &["code"],
            &["errorCode"],
            &["errCode"],
            &["Data", "Code"],
        ],
    );
    let message = first_string_from_paths(
        body,
        &[
            &["Message"],
            &["message"],
            &["msg"],
            &["reason"],
            &["detail"],
        ],
    );
    let success_false =
        first_bool_from_paths(body, &[&["Success"], &["success"], &["ok"]]) == Some(false);
    let code_is_error = code.as_deref().is_some_and(|code| {
        !matches!(
            code.trim().to_ascii_lowercase().as_str(),
            "0" | "200" | "ok" | "success"
        )
    });
    (success_false || code_is_error).then_some(AliyunRtcError { code, message })
}

/// Extracts the request id from an Aliyun RTC response body.
#[must_use]
pub fn rtc_request_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(body, ALIYUN_RTC_REQUEST_ID_PATHS)
}

/// Extracts the next page token/cursor from an Aliyun RTC response body.
#[must_use]
pub fn rtc_next_cursor(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        body,
        &[
            &["NextToken"],
            &["nextToken"],
            &["NextPageToken"],
            &["NextCursor"],
            &["nextCursor"],
            &["Data", "NextToken"],
            &["data", "nextToken"],
            &["data", "nextCursor"],
        ],
    )
}

/// Extracts online participant ids from an Aliyun RTC room response.
#[must_use]
pub fn rtc_room_online_user_ids(body: &JsonValue) -> Vec<String> {
    string_array_from_paths(
        rtc_result(body),
        &[
            &["OnlineUsers"][..],
            &["onlineUsers"][..],
            &["UserList"][..],
            &["userList"][..],
            &["Users"][..],
            &["users"][..],
            &["Participants"][..],
        ],
    )
}

/// Extracts the online participant count, falling back to the participant id count.
#[must_use]
pub fn rtc_room_online_user_count(body: &JsonValue) -> Option<u64> {
    first_u64_from_paths(
        rtc_result(body),
        &[
            &["TotalUser"][..],
            &["TotalUsers"][..],
            &["TotalCount"][..],
            &["count"][..],
            &["OnlineUserCount"][..],
        ],
    )
    .or_else(|| {
        let ids = rtc_room_online_user_ids(body);
        (!ids.is_empty()).then_some(ids.len() as u64)
    })
}

/// Extracts whether an Aliyun RTC room exists.
#[must_use]
pub fn rtc_room_exists(body: &JsonValue) -> Option<bool> {
    first_bool_from_paths(
        rtc_result(body),
        &[
            &["Exists"][..],
            &["exists"][..],
            &["RoomExists"][..],
            &["Channel", "Exists"][..],
        ],
    )
}

/// Extracts the provider room status from an Aliyun RTC response.
#[must_use]
pub fn rtc_room_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["Status"][..],
            &["status"][..],
            &["State"][..],
            &["Channel", "Status"][..],
        ],
    )
}

/// Extracts the provider media-session status from an Aliyun RTC response.
#[must_use]
pub fn rtc_media_session_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["Status"][..],
            &["status"][..],
            &["SessionStatus"][..],
            &["ChannelStatus"][..],
        ],
    )
}

/// Extracts the cloud recording task id from an Aliyun RTC response.
#[must_use]
pub fn rtc_recording_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["TaskId"][..],
            &["taskId"][..],
            &["JobId"][..],
            &["jobId"][..],
            &["RecordId"][..],
            &["recordingId"][..],
        ],
    )
}

/// Extracts the cloud recording task status from an Aliyun RTC response.
#[must_use]
pub fn rtc_recording_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["Status"][..],
            &["status"][..],
            &["TaskStatus"][..],
            &["RecordingStatus"][..],
        ],
    )
}

/// Counts cloud recording artifacts in an Aliyun RTC response.
#[must_use]
pub fn rtc_recording_artifact_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["RecordFiles"][..],
            &["StorageFileList"][..],
            &["Files"][..],
            &["Artifacts"][..],
            &["artifacts"][..],
        ],
    )
}

/// Counts real-time quality samples in an Aliyun RTC response.
#[must_use]
pub fn rtc_quality_sample_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["Data"][..],
            &["Samples"][..],
            &["samples"][..],
            &["Metrics"][..],
            &["QualityData"][..],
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
    fn builds_aliyun_query_parameters_in_order() {
        let request = build_request(
            "https://rtc.aliyun.local/openapi",
            "cn-shanghai",
            "aliyun.channel.state.snapshot",
            Some("room-1"),
            Some("aliyun:session-1"),
            Some("next-1"),
        );
        assert_eq!(request.method, "GET");
        assert_eq!(request.body, "");
        let names = request
            .query
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            vec!["Action", "RegionId", "ChannelId", "SessionId", "NextToken"]
        );
    }

    #[test]
    fn builds_signed_aliyun_query_with_signature_and_app_id() {
        let request = build_signed_request(
            &AliyunRtcRequestConfig {
                endpoint: "https://rtc.aliyun.local/openapi".into(),
                version: "2018-05-01".into(),
                region: "cn-shanghai".into(),
                access_key_id: "AKID_PROFILE".into(),
                access_key_secret: "SECRET_PROFILE".into(),
            },
            &AliyunRtcQuery {
                action: "aliyun.channel.state.snapshot".into(),
                app_id: Some("aliyun-app-1".into()),
                room_id: Some("room-1".into()),
                provider_session_id: Some("aliyun:session-1".into()),
                cursor: None,
            },
            "2026-06-10T00:00:01Z",
            "nonce-1",
        )
        .expect("signed aliyun request");
        let names = request
            .query
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        assert!(names.contains(&"Action"));
        assert!(names.contains(&"AppId"));
        assert!(names.contains(&"AccessKeyId"));
        assert!(names.contains(&"Signature"));
        assert!(
            !request
                .query
                .iter()
                .any(|(_, value)| value.contains("SECRET_PROFILE"))
        );
    }

    #[test]
    fn parses_aliyun_response_fields_errors_and_cursors() {
        let body = serde_json::json!({
            "Data": {
                "RequestId": "req-1",
                "NextToken": "cursor-2",
                "OnlineUsers": [{"uid": "u1"}, {"uid": "u2"}],
                "TotalUser": "2",
                "Exists": "true",
                "Status": "active"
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
        let recording = serde_json::json!({"Data": {"TaskId": "rec-1", "TaskStatus": "RUNNING", "RecordFiles": [{}, {}]}});
        assert_eq!(rtc_recording_id(&recording).as_deref(), Some("rec-1"));
        assert_eq!(rtc_recording_status(&recording).as_deref(), Some("RUNNING"));
        assert_eq!(rtc_recording_artifact_count(&recording), Some(2));
        let quality = serde_json::json!({"Result": {"Samples": [{}, {}, {}]}});
        assert_eq!(rtc_quality_sample_count(&quality), Some(3));
        let error =
            serde_json::json!({"Success": false, "Error": {"Code": "E1", "Message": "bad"}});
        let parsed = parse_rtc_error(&error);
        assert!(parsed.is_some());
        if let Some(parsed) = parsed {
            assert_eq!(parsed.code.as_deref(), Some("E1"));
            assert_eq!(parsed.message.as_deref(), Some("bad"));
        }
        assert!(parse_rtc_error(&serde_json::json!({"Code": "500", "Message": "oops"})).is_some());
        assert!(parse_rtc_error(&serde_json::json!({"Success": true, "Code": "200"})).is_none());
    }
}

//! Tencent Cloud RTC OpenAPI request construction and signing.

use chrono::{DateTime, Utc};
use sdkwork_open_core::{Error, Result};
use serde_json::{Map, Value as JsonValue};

use crate::TencentCloudCredentials;
use crate::tc3::sign_request;

/// Tencent Cloud RTC action that describes a room.
pub const TENCENT_RTC_ACTION_DESCRIBE_ROOM_INFO: &str = "DescribeRoomInfo";
/// Tencent Cloud RTC action that lists cloud recording tasks.
pub const TENCENT_RTC_ACTION_DESCRIBE_CLOUD_RECORDING: &str = "DescribeCloudRecording";
/// Tencent Cloud RTC action that reads real-time quality samples.
pub const TENCENT_RTC_ACTION_DESCRIBE_QUALITY: &str = "DescribeTRTCRealTimeQualityData";

/// Tencent Cloud RTC action that starts a CDN relay stream.
pub const TENCENT_RTC_ACTION_START_PUBLISH_CDN_STREAM: &str = "StartPublishCdnStream";
/// Tencent Cloud RTC action that stops a CDN relay stream.
pub const TENCENT_RTC_ACTION_STOP_PUBLISH_CDN_STREAM: &str = "StopPublishCdnStream";

/// Configuration needed to construct one Tencent Cloud RTC OpenAPI request.
#[derive(Clone, Debug)]
pub struct TencentRtcRequestConfig {
    /// API endpoint URL.
    pub endpoint: String,
    /// API host used in the signed headers.
    pub host: String,
    /// Tencent Cloud region.
    pub region: String,
    /// RTC API version.
    pub api_version: String,
    /// Tencent Cloud credentials.
    pub credentials: TencentCloudCredentials,
}

/// Parts of a Tencent Cloud RTC provider query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TencentRtcQuery {
    /// Tencent Cloud RTC action name.
    pub action: String,
    /// Optional numeric SDKAppId.
    pub sdk_app_id: Option<String>,
    /// Optional room id.
    pub room_id: Option<String>,
    /// Optional pagination cursor.
    pub cursor: Option<String>,
}

/// Materialized Tencent Cloud RTC OpenAPI request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TencentRtcOpenApiRequest {
    /// HTTP method.
    pub method: String,
    /// API endpoint URL.
    pub endpoint: String,
    /// API host used in the signed headers.
    pub host: String,
    /// Request path.
    pub path: String,
    /// Tencent Cloud RTC action name.
    pub action: String,
    /// Request headers including the TC3 Authorization header.
    pub headers: Vec<(String, String)>,
    /// JSON request body.
    pub body: String,
}

/// Builds the JSON request body for one Tencent Cloud RTC provider query.
///
/// # Errors
///
/// Returns an input error when `sdk_app_id` is present but not a number.
pub fn build_rtc_query_body(query: &TencentRtcQuery) -> Result<String> {
    let mut body = Map::new();
    if let Some(sdk_app_id) = query
        .sdk_app_id
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let parsed = sdk_app_id.parse::<u64>().map_err(|error| {
            Error::InvalidInput(format!("invalid tencent SDKAppId {sdk_app_id}: {error}"))
        })?;
        body.insert("SdkAppId".into(), JsonValue::from(parsed));
    }
    if let Some(room_id) = query
        .room_id
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        body.insert("RoomId".into(), JsonValue::String(room_id.into()));
    }
    if let Some(cursor) = query
        .cursor
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let cursor_key = if query.action == TENCENT_RTC_ACTION_DESCRIBE_QUALITY {
            "Next"
        } else {
            "PageNumber"
        };
        body.insert(cursor_key.into(), JsonValue::String(cursor.into()));
    }
    serde_json::to_string(&JsonValue::Object(body)).map_err(Error::from)
}

fn signing_time(signed_at: &str) -> (String, String) {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(signed_at) {
        let utc = parsed.with_timezone(&Utc);
        return (
            utc.format("%Y-%m-%d").to_string(),
            utc.timestamp().to_string(),
        );
    }
    ("1970-01-01".into(), "0".into())
}

/// Builds and signs one Tencent Cloud RTC OpenAPI action request.
///
/// # Errors
///
/// Returns an input error when the action or credentials are empty, or when
/// the request body cannot be encoded.
pub fn build_signed_rtc_request(
    config: &TencentRtcRequestConfig,
    action: &str,
    body: &str,
    signed_at: &str,
) -> Result<TencentRtcOpenApiRequest> {
    if config.host.trim().is_empty() || config.endpoint.trim().is_empty() {
        return Err(Error::InvalidInput(
            "tencent rtc request requires an endpoint and host".into(),
        ));
    }
    if config.credentials.secret_id.trim().is_empty()
        || config.credentials.secret_key.trim().is_empty()
    {
        return Err(Error::InvalidInput(
            "tencent rtc request requires credentials".into(),
        ));
    }
    if action.trim().is_empty() {
        return Err(Error::InvalidInput(
            "tencent rtc request requires an action".into(),
        ));
    }
    let (date, timestamp) = signing_time(signed_at);
    let mut headers = vec![
        ("Content-Type".into(), "application/json".into()),
        ("Host".into(), config.host.clone()),
        ("X-TC-Action".into(), action.into()),
        ("X-TC-Version".into(), config.api_version.clone()),
        ("X-TC-Region".into(), config.region.clone()),
        ("X-TC-Timestamp".into(), timestamp.clone()),
    ];
    let signed = sign_request(
        "trtc",
        &config.credentials.secret_id,
        &config.credentials.secret_key,
        "POST",
        &config.host,
        "/",
        "",
        body.as_bytes(),
        timestamp.parse::<i64>().unwrap_or(0),
        &date,
        &headers,
    );
    let authorization = signed.get("authorization").cloned().unwrap_or_default();
    headers.push(("Authorization".into(), authorization));
    Ok(TencentRtcOpenApiRequest {
        method: "POST".into(),
        endpoint: config.endpoint.clone(),
        host: config.host.clone(),
        path: "/".into(),
        action: action.into(),
        headers,
        body: body.into(),
    })
}

/// Tencent Cloud RTC provider error extracted from a response body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TencentRtcError {
    /// Provider error code when present.
    pub code: Option<String>,
    /// Provider error message when present.
    pub message: Option<String>,
}

/// CDN relay identifiers parsed from a Tencent Cloud RTC response.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TencentRtcCdnRelayResponse {
    /// Relay task id (`Response.TaskId`).
    pub task_id: Option<String>,
    /// Push URL (`Response.PublishCdnUrl`).
    pub publish_url: Option<String>,
    /// Play URL (`Response.PlayUrl`).
    pub play_url: Option<String>,
}

fn rtc_response(body: &JsonValue) -> &JsonValue {
    body.get("Response").unwrap_or(body)
}

/// Extracts a Tencent Cloud RTC provider error from a response body.
#[must_use]
pub fn parse_rtc_error(body: &JsonValue) -> Option<TencentRtcError> {
    let error = get_path(body, &["Response", "Error"]).or_else(|| body.get("Error"))?;
    Some(TencentRtcError {
        code: first_string_from_paths(error, &[&["Code"][..], &["code"][..], &[][..]]),
        message: first_string_from_paths(error, &[&["Message"][..], &["message"][..]]),
    })
}

/// Extracts `RequestId` from a Tencent Cloud RTC response body.
#[must_use]
pub fn rtc_request_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        body,
        &[
            &["Response", "RequestId"][..],
            &["Response", "RequestID"][..],
            &["RequestId"][..],
            &["RequestID"][..],
        ],
    )
}

/// Extracts the next page token/cursor from a Tencent Cloud RTC response body.
#[must_use]
pub fn rtc_next_cursor(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        body,
        &[
            &["Response", "Next"][..],
            &["Response", "NextToken"][..],
            &["Response", "NextPageToken"][..],
            &["Response", "NextCursor"][..],
            &["Next"][..],
            &["NextToken"][..],
            &["NextPageToken"][..],
            &["NextCursor"][..],
        ],
    )
}

/// Extracts online participant ids from a Tencent Cloud RTC room response.
#[must_use]
pub fn rtc_room_online_user_ids(body: &JsonValue) -> Vec<String> {
    string_array_from_paths(
        rtc_response(body),
        &[
            &["UserList"][..],
            &["MemberList"][..],
            &["OnlineUserList"][..],
            &["OnlineUsers"][..],
            &["Users"][..],
        ],
    )
}

/// Extracts the online participant count, falling back to the participant id count.
#[must_use]
pub fn rtc_room_online_user_count(body: &JsonValue) -> Option<u64> {
    first_u64_from_paths(
        rtc_response(body),
        &[
            &["TotalUser"][..],
            &["TotalUsers"][..],
            &["UserCount"][..],
            &["OnlineUserCount"][..],
        ],
    )
    .or_else(|| {
        let ids = rtc_room_online_user_ids(body);
        (!ids.is_empty()).then_some(ids.len() as u64)
    })
}

/// Extracts whether a Tencent Cloud RTC room exists.
#[must_use]
pub fn rtc_room_exists(body: &JsonValue) -> Option<bool> {
    first_bool_from_paths(
        rtc_response(body),
        &[
            &["RoomExists"][..],
            &["Exists"][..],
            &["RoomInfo", "RoomExists"][..],
        ],
    )
}

/// Extracts the provider room status from a Tencent Cloud RTC response.
#[must_use]
pub fn rtc_room_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_response(body),
        &[
            &["Status"][..],
            &["State"][..],
            &["RoomInfo", "Status"][..],
            &["RoomInfo", "State"][..],
        ],
    )
}

/// Extracts the provider media-session status from a Tencent Cloud RTC response.
#[must_use]
pub fn rtc_media_session_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_response(body),
        &[
            &["Status"][..],
            &["State"][..],
            &["SessionStatus"][..],
            &["RoomInfo", "Status"][..],
        ],
    )
}

/// Extracts the cloud recording task id from a Tencent Cloud RTC response.
#[must_use]
pub fn rtc_recording_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_response(body),
        &[
            &["TaskId"][..],
            &["RecordTaskId"][..],
            &["RecordingId"][..],
            &["RecordId"][..],
            &["CloudRecordingTaskId"][..],
        ],
    )
}

/// Extracts the cloud recording task status from a Tencent Cloud RTC response.
#[must_use]
pub fn rtc_recording_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_response(body),
        &[
            &["Status"][..],
            &["TaskStatus"][..],
            &["RecordingStatus"][..],
        ],
    )
}

/// Counts cloud recording artifacts in a Tencent Cloud RTC response.
#[must_use]
pub fn rtc_recording_artifact_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_response(body),
        &[
            &["StorageFileList"][..],
            &["RecordFileList"][..],
            &["RecordFiles"][..],
            &["Artifacts"][..],
        ],
    )
}

/// Counts real-time quality samples in a Tencent Cloud RTC response.
#[must_use]
pub fn rtc_quality_sample_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_response(body),
        &[
            &["Data"][..],
            &["MetricList"][..],
            &["QualityData"][..],
            &["QualityMetricList"][..],
            &["Samples"][..],
        ],
    )
}

/// Parses CDN relay identifiers from a Tencent Cloud RTC response body.
#[must_use]
pub fn parse_rtc_cdn_relay_response(body: &JsonValue) -> TencentRtcCdnRelayResponse {
    TencentRtcCdnRelayResponse {
        task_id: body
            .pointer("/Response/TaskId")
            .and_then(JsonValue::as_str)
            .map(str::to_string),
        publish_url: body
            .pointer("/Response/PublishCdnUrl")
            .and_then(JsonValue::as_str)
            .map(str::to_string),
        play_url: body
            .pointer("/Response/PlayUrl")
            .and_then(JsonValue::as_str)
            .map(str::to_string),
    }
}

/// Builds the `StartPublishCdnStream` request body.
///
/// # Errors
///
/// Returns an input error when `sdk_app_id` is present but not a number.
pub fn build_rtc_cdn_relay_start_body(
    room_id: &str,
    sdk_app_id: Option<&str>,
    stream_id: Option<&str>,
    region: Option<&str>,
) -> Result<String> {
    let mut body = Map::new();
    if let Some(sdk_app_id) = sdk_app_id.filter(|value| !value.is_empty()) {
        let parsed = sdk_app_id.parse::<u64>().map_err(|error| {
            Error::InvalidInput(format!("invalid tencent SDKAppId {sdk_app_id}: {error}"))
        })?;
        body.insert("SdkAppId".into(), JsonValue::from(parsed));
    }
    body.insert("RoomId".into(), JsonValue::String(room_id.into()));
    if let Some(stream_id) = stream_id.filter(|value| !value.is_empty()) {
        body.insert("StreamId".into(), JsonValue::String(stream_id.into()));
    }
    if let Some(region) = region.filter(|value| !value.is_empty()) {
        body.insert("Region".into(), JsonValue::String(region.into()));
    }
    serde_json::to_string(&JsonValue::Object(body)).map_err(Error::from)
}

/// Builds the `StopPublishCdnStream` request body.
///
/// # Errors
///
/// Returns an input error when `sdk_app_id` is present but not a number.
pub fn build_rtc_cdn_relay_stop_body(relay_id: &str, sdk_app_id: Option<&str>) -> Result<String> {
    let mut body = Map::new();
    if let Some(sdk_app_id) = sdk_app_id.filter(|value| !value.is_empty()) {
        let parsed = sdk_app_id.parse::<u64>().map_err(|error| {
            Error::InvalidInput(format!("invalid tencent SDKAppId {sdk_app_id}: {error}"))
        })?;
        body.insert("SdkAppId".into(), JsonValue::from(parsed));
    }
    body.insert("TaskId".into(), JsonValue::String(relay_id.into()));
    serde_json::to_string(&JsonValue::Object(body)).map_err(Error::from)
}

fn get_path<'a>(value: &'a JsonValue, path: &[&str]) -> Option<&'a JsonValue> {
    let mut current = value;
    for segment in path {
        current = current.get(*segment)?;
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
                    .and_then(|value| match value.to_ascii_lowercase().as_str() {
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

    fn config() -> TencentRtcRequestConfig {
        TencentRtcRequestConfig {
            endpoint: "https://trtc.tencentcloudapi.com".into(),
            host: "trtc.tencentcloudapi.com".into(),
            region: "ap-guangzhou".into(),
            api_version: "2019-07-22".into(),
            credentials: TencentCloudCredentials::new("id", "key"),
        }
    }

    #[test]
    fn rtc_query_body_uses_numeric_sdk_app_id_and_action_cursor_key() {
        let mut query = TencentRtcQuery {
            action: TENCENT_RTC_ACTION_DESCRIBE_QUALITY.into(),
            sdk_app_id: Some("1400000000".into()),
            room_id: Some("room-1".into()),
            cursor: Some("next-1".into()),
        };
        let body = build_rtc_query_body(&query).expect("body");
        assert!(body.contains("\"SdkAppId\":1400000000"));
        assert!(body.contains("\"Next\":\"next-1\""));
        query.action = TENCENT_RTC_ACTION_DESCRIBE_ROOM_INFO.into();
        let body = build_rtc_query_body(&query).expect("body");
        assert!(body.contains("\"PageNumber\":\"next-1\""));
    }

    #[test]
    fn signed_rtc_request_contains_tc3_headers_and_body() {
        let body = build_rtc_query_body(&TencentRtcQuery {
            action: TENCENT_RTC_ACTION_DESCRIBE_ROOM_INFO.into(),
            sdk_app_id: Some("1400000000".into()),
            room_id: Some("room-1".into()),
            cursor: None,
        })
        .expect("body");
        let request = build_signed_rtc_request(
            &config(),
            TENCENT_RTC_ACTION_DESCRIBE_ROOM_INFO,
            &body,
            "2026-06-27T12:00:00.000Z",
        )
        .expect("request");
        assert_eq!(request.method, "POST");
        assert_eq!(request.endpoint, "https://trtc.tencentcloudapi.com");
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization"
                    && value.starts_with("TC3-HMAC-SHA256 "))
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-TC-Action" && value == "DescribeRoomInfo")
        );
        assert!(request.body.contains("\"SdkAppId\":1400000000"));
    }

    #[test]
    fn parses_rtc_response_fields_errors_and_cursors() {
        let body = serde_json::json!({
            "Response": {
                "RequestId": "req-1",
                "Next": "cursor-2",
                "TotalUser": "2",
                "RoomExists": "true",
                "Status": "in_use",
                "TaskId": "task-1",
                "TaskStatus": "RUNNING",
                "StorageFileList": [{"FilePath": "a"}, {"FilePath": "b"}],
                "Data": [{"Value": 1}, {"Value": 2}, {"Value": 3}],
                "UserList": [{"UserId": "u1"}, {"UserId": "u2"}],
                "Error": {"Code": "ErrCode", "Message": "bad"}
            }
        });
        assert_eq!(rtc_request_id(&body).as_deref(), Some("req-1"));
        assert_eq!(rtc_next_cursor(&body).as_deref(), Some("cursor-2"));
        assert_eq!(rtc_room_online_user_ids(&body), vec!["u1", "u2"]);
        assert_eq!(rtc_room_online_user_count(&body), Some(2));
        assert_eq!(rtc_room_exists(&body), Some(true));
        assert_eq!(rtc_room_status(&body).as_deref(), Some("in_use"));
        assert_eq!(rtc_media_session_status(&body).as_deref(), Some("in_use"));
        let recording = serde_json::json!({
            "Response": {
                "TaskId": "task-1",
                "TaskStatus": "RUNNING",
                "StorageFileList": [{"FilePath": "a"}, {"FilePath": "b"}]
            }
        });
        assert_eq!(rtc_recording_id(&recording).as_deref(), Some("task-1"));
        assert_eq!(rtc_recording_status(&recording).as_deref(), Some("RUNNING"));
        assert_eq!(rtc_recording_artifact_count(&recording), Some(2));
        let quality =
            serde_json::json!({"Response": {"Data": [{"Value": 1}, {"Value": 2}, {"Value": 3}]}});
        assert_eq!(rtc_quality_sample_count(&quality), Some(3));
        let error = parse_rtc_error(&body);
        assert_eq!(
            error.as_ref().and_then(|error| error.code.as_deref()),
            Some("ErrCode")
        );
        assert_eq!(
            error.as_ref().and_then(|error| error.message.as_deref()),
            Some("bad")
        );
    }

    #[test]
    fn builds_cdn_relay_bodies_and_parses_relay_response() -> Result<()> {
        let start = build_rtc_cdn_relay_start_body(
            "room-1",
            Some("1400000000"),
            Some("stream-1"),
            Some("ap-guangzhou"),
        )?;
        assert!(start.contains("\"SdkAppId\":1400000000"));
        assert!(start.contains("\"RoomId\":\"room-1\""));
        assert!(start.contains("\"StreamId\":\"stream-1\""));
        assert!(start.contains("\"Region\":\"ap-guangzhou\""));
        let stop = build_rtc_cdn_relay_stop_body("task-1", Some("1400000000"))?;
        assert!(stop.contains("\"TaskId\":\"task-1\""));
        assert!(build_rtc_cdn_relay_start_body("room-1", Some("bad"), None, None).is_err());
        let relay = parse_rtc_cdn_relay_response(&serde_json::json!({
            "Response": {"TaskId": "task-1", "PublishCdnUrl": "rtmp://push", "PlayUrl": "https://play"}
        }));
        assert_eq!(relay.task_id.as_deref(), Some("task-1"));
        assert_eq!(relay.publish_url.as_deref(), Some("rtmp://push"));
        assert_eq!(relay.play_url.as_deref(), Some("https://play"));
        Ok(())
    }
}

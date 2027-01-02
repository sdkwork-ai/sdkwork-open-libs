//! Volcengine RTC OpenAPI request construction and HMAC-SHA256 signing.

use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{Error, Result};
use serde_json::Value as JsonValue;
use sha2::{Digest as _, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// Volcengine RTC action that lists online room users.
pub const VOLCENGINE_RTC_ACTION_GET_ROOM_ONLINE_USERS: &str = "GetRoomOnlineUsers";
/// Volcengine RTC action that describes a room.
pub const VOLCENGINE_RTC_ACTION_GET_ROOM_INFO: &str = "GetRoomInfo";
/// Volcengine RTC action that queries a cloud recording task.
pub const VOLCENGINE_RTC_ACTION_GET_RECORD_TASK: &str = "GetRecordTask";
/// Volcengine RTC action that reads realtime quality metrics.
pub const VOLCENGINE_RTC_ACTION_DESCRIBE_QUALITY: &str = "DescribeRealtimeQualityMetric";

/// Configuration needed to construct one Volcengine RTC OpenAPI request.
#[derive(Clone, Debug)]
pub struct VolcengineRtcRequestConfig {
    /// API endpoint URL.
    pub endpoint: String,
    /// API host used in the signed headers.
    pub host: String,
    /// Volcengine region.
    pub region: String,
    /// RTC API version.
    pub api_version: String,
    /// Volcengine access key id.
    pub access_key_id: String,
    /// Volcengine secret access key.
    pub secret_access_key: String,
}

/// Parts of a Volcengine RTC provider query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VolcengineRtcQuery {
    /// Volcengine RTC action name.
    pub action: String,
    /// Optional application id.
    pub app_id: Option<String>,
    /// Optional room id.
    pub room_id: Option<String>,
    /// Optional pagination cursor.
    pub cursor: Option<String>,
}

/// Materialized Volcengine RTC OpenAPI request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolcengineRtcOpenApiRequest {
    /// HTTP method.
    pub method: String,
    /// API endpoint URL.
    pub endpoint: String,
    /// API host used in the signed headers.
    pub host: String,
    /// Request path.
    pub path: String,
    /// Volcengine RTC action name.
    pub action: String,
    /// Request headers including the HMAC Authorization header.
    pub headers: Vec<(String, String)>,
    /// Sorted query parameters.
    pub query: Vec<(String, String)>,
    /// Request body, empty for GET queries.
    pub body: String,
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Result<Vec<u8>> {
    let mut mac = HmacSha256::new_from_slice(key)
        .map_err(|_| Error::Crypto("invalid volcengine signing key".into()))?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn percent_encode(value: &str) -> String {
    value
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![byte as char]
            }
            _ => format!("%{byte:02X}").chars().collect(),
        })
        .collect()
}

fn canonical_query(query: &[(String, String)]) -> String {
    query
        .iter()
        .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn signing_time(signed_at: &str) -> (String, String) {
    if signed_at.len() >= 19 && signed_at.is_ascii() {
        let short_date = format!(
            "{}{}{}",
            &signed_at[0..4],
            &signed_at[5..7],
            &signed_at[8..10]
        );
        let signing_time = format!(
            "{}T{}{}{}Z",
            short_date,
            &signed_at[11..13],
            &signed_at[14..16],
            &signed_at[17..19]
        );
        return (short_date, signing_time);
    }
    ("19700101".into(), "19700101T000000Z".into())
}

/// Builds and signs one Volcengine RTC OpenAPI GET action request.
///
/// # Errors
///
/// Returns an input error when the endpoint, action, or credentials are empty.
pub fn build_signed_rtc_request(
    config: &VolcengineRtcRequestConfig,
    query: &VolcengineRtcQuery,
    signed_at: &str,
) -> Result<VolcengineRtcOpenApiRequest> {
    if config.endpoint.trim().is_empty() || config.host.trim().is_empty() {
        return Err(Error::InvalidInput(
            "volcengine rtc request requires an endpoint and host".into(),
        ));
    }
    if config.access_key_id.trim().is_empty() || config.secret_access_key.trim().is_empty() {
        return Err(Error::InvalidInput(
            "volcengine rtc request requires credentials".into(),
        ));
    }
    if query.action.trim().is_empty() {
        return Err(Error::InvalidInput(
            "volcengine rtc request requires an action".into(),
        ));
    }
    let body = String::new();
    let payload_hash = hex::encode(Sha256::digest(body.as_bytes()));
    let mut parameters = vec![
        ("Action".to_string(), query.action.clone()),
        ("Version".to_string(), config.api_version.clone()),
    ];
    if let Some(app_id) = query
        .app_id
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        parameters.push(("AppId".to_string(), app_id.to_string()));
    }
    if let Some(room_id) = query
        .room_id
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        parameters.push(("RoomId".to_string(), room_id.to_string()));
    }
    if let Some(cursor) = query
        .cursor
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        parameters.push(("PageToken".to_string(), cursor.to_string()));
    }
    parameters.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));

    let canonical_query = canonical_query(parameters.as_slice());
    let (short_date, signing_time) = signing_time(signed_at);
    let canonical_headers = format!(
        "content-type:application/json\nhost:{}\nx-content-sha256:{}\nx-date:{}\n",
        config.host, payload_hash, signing_time
    );
    let signed_headers = "content-type;host;x-content-sha256;x-date";
    let canonical_request = format!(
        "GET\n/\n{}\n{}\n{}\n{}",
        canonical_query, canonical_headers, signed_headers, payload_hash
    );
    let scope = format!("{}/{}/rtc/request", short_date, config.region);
    let string_to_sign = format!(
        "HMAC-SHA256\n{}\n{}\n{}",
        signing_time,
        scope,
        hex::encode(Sha256::digest(canonical_request.as_bytes()))
    );
    let signing_key = hmac_sha256(config.secret_access_key.as_bytes(), short_date.as_bytes())?;
    let signing_key = hmac_sha256(&signing_key, config.region.as_bytes())?;
    let signing_key = hmac_sha256(&signing_key, b"rtc")?;
    let signing_key = hmac_sha256(&signing_key, b"request")?;
    let signature = hex::encode(hmac_sha256(&signing_key, string_to_sign.as_bytes())?);
    let authorization = format!(
        "HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
        config.access_key_id
    );

    Ok(VolcengineRtcOpenApiRequest {
        method: "GET".into(),
        endpoint: config.endpoint.clone(),
        host: config.host.clone(),
        path: "/".into(),
        action: query.action.clone(),
        headers: vec![
            ("Content-Type".into(), "application/json".into()),
            ("Host".into(), config.host.clone()),
            ("X-Date".into(), signing_time),
            ("X-Content-Sha256".into(), payload_hash),
            ("Authorization".into(), authorization),
        ],
        query: parameters,
        body,
    })
}

/// Volcengine RTC provider error extracted from a response body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolcengineRtcError {
    /// Provider error code when present.
    pub code: Option<String>,
    /// Provider error message when present.
    pub message: Option<String>,
}

fn rtc_result(body: &JsonValue) -> &JsonValue {
    body.get("Result").unwrap_or(body)
}

/// Extracts a Volcengine RTC provider error from a response body.
#[must_use]
pub fn parse_rtc_error(body: &JsonValue) -> Option<VolcengineRtcError> {
    let error = get_path(body, &["ResponseMetadata", "Error"]).or_else(|| body.get("Error"))?;
    Some(VolcengineRtcError {
        code: first_string_from_paths(error, &[&["Code"], &["CodeN"], &["code"], &[]]),
        message: first_string_from_paths(error, &[&["Message"], &["message"]]),
    })
}

/// Extracts the request id from a Volcengine RTC response body.
#[must_use]
pub fn rtc_request_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        body,
        &[
            &["ResponseMetadata", "RequestId"],
            &["ResponseMetadata", "RequestID"],
            &["RequestId"],
            &["RequestID"],
        ],
    )
}

/// Extracts the next page token/cursor from a Volcengine RTC response body.
#[must_use]
pub fn rtc_next_cursor(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        body,
        &[
            &["Result", "NextPageToken"],
            &["Result", "NextToken"],
            &["Result", "NextCursor"],
            &["Result", "Next"],
            &["NextPageToken"],
            &["NextToken"],
            &["NextCursor"],
            &["Next"],
        ],
    )
}

/// Extracts online participant ids from a Volcengine RTC room response.
#[must_use]
pub fn rtc_room_online_user_ids(body: &JsonValue) -> Vec<String> {
    string_array_from_paths(
        rtc_result(body),
        &[
            &["VisibleUserList"][..],
            &["UserList"][..],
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
        rtc_result(body),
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

/// Extracts whether a Volcengine RTC room exists.
#[must_use]
pub fn rtc_room_exists(body: &JsonValue) -> Option<bool> {
    first_bool_from_paths(
        rtc_result(body),
        &[
            &["RoomExists"][..],
            &["Exists"][..],
            &["RoomInfo", "RoomExists"][..],
        ],
    )
}

/// Extracts the provider room status from a Volcengine RTC response.
#[must_use]
pub fn rtc_room_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["Status"][..],
            &["State"][..],
            &["RoomInfo", "Status"][..],
            &["RoomInfo", "State"][..],
        ],
    )
}

/// Extracts the provider media-session status from a Volcengine RTC response.
#[must_use]
pub fn rtc_media_session_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["Status"][..],
            &["State"][..],
            &["SessionStatus"][..],
            &["RoomInfo", "Status"][..],
        ],
    )
}

/// Extracts the cloud recording task id from a Volcengine RTC response.
#[must_use]
pub fn rtc_recording_id(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["TaskId"][..],
            &["RecordTaskId"][..],
            &["RecordingId"][..],
            &["RecordTask", "TaskId"][..],
            &["RecordTask", "RecordTaskId"][..],
            &["RecordTask", "RecordingId"][..],
        ],
    )
}

/// Extracts the cloud recording task status from a Volcengine RTC response.
#[must_use]
pub fn rtc_recording_status(body: &JsonValue) -> Option<String> {
    first_string_from_paths(
        rtc_result(body),
        &[
            &["Status"][..],
            &["TaskStatus"][..],
            &["RecordTask", "Status"][..],
            &["RecordTask", "TaskStatus"][..],
        ],
    )
}

/// Counts cloud recording artifacts in a Volcengine RTC response.
#[must_use]
pub fn rtc_recording_artifact_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["RecordFiles"][..],
            &["RecordFileList"][..],
            &["StorageFileList"][..],
            &["Artifacts"][..],
            &["RecordTask", "RecordFiles"][..],
        ],
    )
}

/// Counts real-time quality samples in a Volcengine RTC response.
#[must_use]
pub fn rtc_quality_sample_count(body: &JsonValue) -> Option<u64> {
    first_array_len_from_paths(
        rtc_result(body),
        &[
            &["MetricList"][..],
            &["QualityMetricList"][..],
            &["Samples"][..],
        ],
    )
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

    fn config() -> VolcengineRtcRequestConfig {
        VolcengineRtcRequestConfig {
            endpoint: "https://rtc.volcengineapi.com".into(),
            host: "rtc.volcengineapi.com".into(),
            region: "cn-north-1".into(),
            api_version: "2022-10-01".into(),
            access_key_id: "ak".into(),
            secret_access_key: "sk".into(),
        }
    }

    #[test]
    fn signed_request_sorts_query_and_adds_hmac_headers() {
        let request = build_signed_rtc_request(
            &config(),
            &VolcengineRtcQuery {
                action: VOLCENGINE_RTC_ACTION_GET_ROOM_INFO.into(),
                app_id: Some("app-1".into()),
                room_id: Some("room-1".into()),
                cursor: Some("page-1".into()),
            },
            "2026-06-27T12:00:00.000Z",
        )
        .expect("request");
        assert_eq!(request.method, "GET");
        let query_names = request
            .query
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            query_names,
            vec!["Action", "AppId", "PageToken", "RoomId", "Version"]
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization"
                    && value
                        .starts_with("HMAC-SHA256 Credential=ak/20260627/cn-north-1/rtc/request,"))
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-Date" && value == "20260627T120000Z")
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, _)| name == "X-Content-Sha256")
        );
    }

    #[test]
    fn parses_volcengine_response_fields_errors_and_cursors() {
        let body = serde_json::json!({
            "ResponseMetadata": {"RequestId": "req-1"},
            "Result": {
                "NextPageToken": "cursor-2",
                "VisibleUserList": [{"UserId": "u1"}, {"UserId": "u2"}],
                "TotalUser": "2",
                "RoomExists": "true",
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
        let recording = serde_json::json!({"Result": {"TaskId": "rec-1", "TaskStatus": "RUNNING", "RecordFiles": [{}, {}]}});
        assert_eq!(rtc_recording_id(&recording).as_deref(), Some("rec-1"));
        assert_eq!(rtc_recording_status(&recording).as_deref(), Some("RUNNING"));
        assert_eq!(rtc_recording_artifact_count(&recording), Some(2));
        let quality = serde_json::json!({"Result": {"MetricList": [{}, {}, {}]}});
        assert_eq!(rtc_quality_sample_count(&quality), Some(3));
        let error =
            serde_json::json!({"ResponseMetadata": {"Error": {"Code": "E1", "Message": "bad"}}});
        let parsed = parse_rtc_error(&error);
        assert!(parsed.is_some());
        if let Some(parsed) = parsed {
            assert_eq!(parsed.code.as_deref(), Some("E1"));
            assert_eq!(parsed.message.as_deref(), Some("bad"));
        }
    }
}

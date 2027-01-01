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
}

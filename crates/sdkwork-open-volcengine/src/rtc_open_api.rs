//! Volcengine RTC OpenAPI request construction and HMAC-SHA256 signing.

use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{Error, Result};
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
}

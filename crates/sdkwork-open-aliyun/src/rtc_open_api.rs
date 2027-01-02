//! Alibaba Cloud RTC OpenAPI query request construction.

use sdkwork_open_core::{Error, Result};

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
}

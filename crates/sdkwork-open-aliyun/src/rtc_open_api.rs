//! Alibaba Cloud RTC OpenAPI query request construction.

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
}

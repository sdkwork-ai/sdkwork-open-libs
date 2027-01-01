//! Alibaba Cloud CDN usage query client (Cdn 2018-05-10 RPC).

use std::sync::Arc;

use sdkwork_open_core::{HttpTransport, Result};
use serde_json::Value;

use crate::{AliyunCredentials, AliyunRpcClient};

/// Alibaba Cloud CDN API endpoint.
pub const CDN_ENDPOINT: &str = "https://cdn.aliyuncs.com/";
/// Alibaba Cloud CDN API version.
pub const CDN_API_VERSION: &str = "2018-05-10";
/// CDN egress traffic action.
pub const ACTION_TRAFFIC: &str = "DescribeDomainTrafficData";
/// CDN billing usage action.
pub const ACTION_USAGE: &str = "DescribeDomainUsageData";
/// CDN origin traffic action.
pub const ACTION_SRC_TRAFFIC: &str = "DescribeDomainSrcTrafficData";

/// Alibaba Cloud CDN API client.
#[derive(Clone)]
pub struct AliyunCdnClient {
    client: AliyunRpcClient,
}

impl AliyunCdnClient {
    /// Creates a CDN client for the public Alibaba Cloud endpoint.
    #[must_use]
    pub fn new(credentials: AliyunCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self::with_endpoint(CDN_ENDPOINT, credentials, transport)
    }

    /// Creates a CDN client for an explicit endpoint (sovereign cloud or test).
    #[must_use]
    pub fn with_endpoint(
        endpoint: impl Into<String>,
        credentials: AliyunCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            client: AliyunRpcClient::new(endpoint, CDN_API_VERSION, credentials, transport),
        }
    }

    /// Fetches egress traffic data for one domain.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, provider, or response decoding errors.
    pub async fn describe_domain_traffic_data(
        &self,
        domain: &str,
        start_time: &str,
        end_time: &str,
        interval: &str,
    ) -> Result<Value> {
        self.client
            .call(
                ACTION_TRAFFIC,
                &window_params(domain, start_time, end_time, interval, &[]),
            )
            .await
    }

    /// Fetches billing usage (`Field=acc`, all areas) for one domain.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, provider, or response decoding errors.
    pub async fn describe_domain_usage_data(
        &self,
        domain: &str,
        start_time: &str,
        end_time: &str,
        interval: &str,
    ) -> Result<Value> {
        self.client
            .call(
                ACTION_USAGE,
                &window_params(
                    domain,
                    start_time,
                    end_time,
                    interval,
                    &[("Field", "acc"), ("Area", "all")],
                ),
            )
            .await
    }

    /// Fetches origin traffic data for one domain.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, provider, or response decoding errors.
    pub async fn describe_domain_src_traffic_data(
        &self,
        domain: &str,
        start_time: &str,
        end_time: &str,
        interval: &str,
    ) -> Result<Value> {
        self.client
            .call(
                ACTION_SRC_TRAFFIC,
                &window_params(domain, start_time, end_time, interval, &[]),
            )
            .await
    }
}

fn window_params(
    domain: &str,
    start_time: &str,
    end_time: &str,
    interval: &str,
    extra: &[(&str, &str)],
) -> Vec<(String, String)> {
    let mut params = vec![
        ("DomainName".to_string(), domain.to_string()),
        ("StartTime".to_string(), start_time.to_string()),
        ("EndTime".to_string(), end_time.to_string()),
        ("Interval".to_string(), interval.to_string()),
    ];
    params.extend(
        extra
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string())),
    );
    params
}

/// Chooses the finest Aliyun interval whose single-query span covers a window.
#[must_use]
pub fn interval_for_span(span_seconds: i64) -> &'static str {
    const DAY: i64 = 86_400;
    if span_seconds <= 3 * DAY {
        "300"
    } else if span_seconds <= 31 * DAY {
        "3600"
    } else {
        "86400"
    }
}

/// Parses a `*PerInterval.DataModule[]` series of `{TimeStamp, Value}` strings.
///
/// Malformed rows are skipped rather than failing the whole pull so one bad
/// slice does not discard the rest of the coverage window.
#[must_use]
pub fn parse_series(root: &Value, interval_key: &str) -> Vec<(String, i64)> {
    let Some(modules) = root
        .get(interval_key)
        .and_then(|interval| interval.get("DataModule"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    modules
        .iter()
        .filter_map(|module| {
            let ts = module.get("TimeStamp")?.as_str()?.to_owned();
            let raw = module.get("Value")?.as_str()?;
            let value: i64 = raw.trim().parse().ok()?;
            (value >= 0).then_some((ts, value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use serde_json::json;

    #[test]
    fn interval_choice_matches_documented_spans() {
        assert_eq!(interval_for_span(3 * 86_400), "300");
        assert_eq!(interval_for_span(3 * 86_400 + 1), "3600");
        assert_eq!(interval_for_span(31 * 86_400), "3600");
        assert_eq!(interval_for_span(31 * 86_400 + 1), "86400");
    }

    #[test]
    fn parse_series_reads_modules_and_skips_bad_rows() {
        let root: Value = json!({
            "TrafficDataPerInterval": {"DataModule": [
                {"TimeStamp": "2026-11-26T00:00:00Z", "Value": "423304182"},
                {"TimeStamp": "2026-11-26T00:05:00Z", "Value": "-1"},
                {"TimeStamp": "2026-11-26T00:10:00Z", "Value": "oops"}
            ]}
        });
        assert_eq!(
            parse_series(&root, "TrafficDataPerInterval"),
            [("2026-11-26T00:00:00Z".to_owned(), 423_304_182)]
        );
    }

    #[tokio::test]
    async fn uses_cdn_endpoint_version_domain_and_rpc_signature() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"Code": "OK"}))
            .expect("response");
        let client = AliyunCdnClient::new(
            AliyunCredentials::new("testid", "testsecret"),
            transport.clone(),
        );
        let response = client
            .describe_domain_traffic_data(
                "cdn.example.com",
                "2026-11-26T00:00:00Z",
                "2026-11-26T01:00:00Z",
                "300",
            )
            .await
            .expect("response");
        assert_eq!(response["Code"], "OK");
        let request = transport.last_request().expect("request");
        assert!(request.url.starts_with("https://cdn.aliyuncs.com/?"));
        assert!(request.url.contains("Action=DescribeDomainTrafficData"));
        assert!(request.url.contains("Version=2018-05-10"));
        assert!(request.url.contains("DomainName=cdn.example.com"));
        assert!(request.url.contains("AccessKeyId=testid"));
        assert!(request.url.contains("Signature="));
    }

    #[tokio::test]
    async fn usage_request_includes_field_and_area() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"Code": "OK"}))
            .expect("response");
        let client = AliyunCdnClient::new(
            AliyunCredentials::new("testid", "testsecret"),
            transport.clone(),
        );
        client
            .describe_domain_usage_data(
                "cdn.example.com",
                "2026-11-26T00:00:00Z",
                "2026-11-26T01:00:00Z",
                "300",
            )
            .await
            .expect("response");
        let request = transport.last_request().expect("request");
        assert!(request.url.contains("Action=DescribeDomainUsageData"));
        assert!(request.url.contains("Field=acc"));
        assert!(request.url.contains("Area=all"));
    }
}

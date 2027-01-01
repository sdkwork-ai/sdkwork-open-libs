//! Tencent Cloud CDN usage query client (cdn 2018-06-06, TC3-HMAC-SHA256).

use std::sync::Arc;

use chrono::{DateTime, NaiveDateTime, Utc};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde_json::{Value, json};

use crate::TencentCloudCredentials;
use crate::tc3::sign_request;

/// Tencent Cloud CDN API host.
pub const CDN_HOST: &str = "cdn.tencentcloudapi.com";
/// Tencent Cloud CDN API endpoint.
pub const CDN_ENDPOINT: &str = "https://cdn.tencentcloudapi.com/";
/// Tencent Cloud CDN API version.
pub const CDN_API_VERSION: &str = "2018-06-06";
/// CDN access metric action.
pub const ACTION_CDN_DATA: &str = "DescribeCdnData";
/// CDN origin metric action.
pub const ACTION_ORIGIN_DATA: &str = "DescribeOriginData";

/// Tencent Cloud CDN usage query client.
#[derive(Clone)]
pub struct TencentCdnClient {
    endpoint: String,
    host: String,
    credentials: TencentCloudCredentials,
    transport: Arc<dyn HttpTransport>,
}

impl TencentCdnClient {
    /// Creates a CDN client for the public Tencent Cloud endpoint.
    #[must_use]
    pub fn new(credentials: TencentCloudCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self::with_endpoint(CDN_ENDPOINT, credentials, transport)
    }

    /// Creates a CDN client for an explicit endpoint (private cloud or test).
    #[must_use]
    pub fn with_endpoint(
        endpoint: impl Into<String>,
        credentials: TencentCloudCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let endpoint = endpoint.into();
        let host = url::Url::parse(&endpoint)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
            .unwrap_or_else(|| CDN_HOST.to_string());
        Self {
            endpoint,
            host,
            credentials,
            transport,
        }
    }

    /// Fetches CdnData samples for one metric, domain, and area.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, provider, or response decoding errors.
    pub async fn describe_cdn_metric(
        &self,
        metric: &str,
        domain: &str,
        area: &str,
        start_time: &str,
        end_time: &str,
        interval: &str,
    ) -> Result<Vec<(String, i64)>> {
        self.describe_metric(
            ACTION_CDN_DATA,
            metric,
            domain,
            area,
            start_time,
            end_time,
            interval,
        )
        .await
    }

    /// Fetches OriginData samples for one metric, domain, and area.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, provider, or response decoding errors.
    pub async fn describe_origin_metric(
        &self,
        metric: &str,
        domain: &str,
        area: &str,
        start_time: &str,
        end_time: &str,
        interval: &str,
    ) -> Result<Vec<(String, i64)>> {
        self.describe_metric(
            ACTION_ORIGIN_DATA,
            metric,
            domain,
            area,
            start_time,
            end_time,
            interval,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn describe_metric(
        &self,
        action: &str,
        metric: &str,
        domain: &str,
        area: &str,
        start_time: &str,
        end_time: &str,
        interval: &str,
    ) -> Result<Vec<(String, i64)>> {
        let payload = json!({
            "StartTime": format_tencent_time(start_time)?,
            "EndTime": format_tencent_time(end_time)?,
            "Metric": metric,
            "Domains": [domain],
            "Interval": interval,
            "Detail": true,
            "Area": area,
            "TimeZone": "UTC+00:00",
        });
        let payload_text = payload.to_string();
        let timestamp = Utc::now().timestamp();
        let date = DateTime::from_timestamp(timestamp, 0)
            .map(|moment| moment.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        let signing_headers = vec![
            (
                "Content-Type".to_string(),
                "application/json; charset=utf-8".to_string(),
            ),
            ("Host".to_string(), self.host.clone()),
            ("X-TC-Action".to_string(), action.to_string()),
            ("X-TC-Version".to_string(), CDN_API_VERSION.to_string()),
            ("X-TC-Timestamp".to_string(), timestamp.to_string()),
        ];
        let signed = sign_request(
            "cdn",
            &self.credentials.secret_id,
            &self.credentials.secret_key,
            "POST",
            &self.host,
            "/",
            "",
            payload_text.as_bytes(),
            timestamp,
            &date,
            &signing_headers,
        );
        let authorization = signed.get("authorization").cloned().unwrap_or_default();
        let mut request = HttpRequest::new(HttpMethod::Post, &self.endpoint)
            .header("Content-Type", "application/json; charset=utf-8")
            .header("Host", &self.host)
            .header("X-TC-Action", action)
            .header("X-TC-Version", CDN_API_VERSION)
            .header("X-TC-Timestamp", timestamp.to_string())
            .header("Authorization", authorization);
        if let Some(token) = &self.credentials.token {
            request = request.header("X-TC-Token", token);
        }
        let request =
            request.raw_body(payload_text.into_bytes(), "application/json; charset=utf-8");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let parsed: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!(
                "Tencent CDN response is not JSON (status {}): {error}",
                response.status
            ))
        })?;
        let envelope = parsed.get("Response").cloned().unwrap_or(Value::Null);
        if let Some(error) = envelope.get("Error") {
            let code = error
                .get("Code")
                .and_then(Value::as_str)
                .unwrap_or("Unknown");
            let message = error
                .get("Message")
                .and_then(Value::as_str)
                .unwrap_or("Tencent CDN provider error");
            return Err(Error::provider(
                code,
                message.to_string(),
                Some(response.status),
            ));
        }
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "TENCENT_CDN_HTTP_ERROR",
                format!("Tencent CDN returned HTTP {}", response.status),
                Some(response.status),
            ));
        }
        Ok(parse_detail_data(&envelope, domain))
    }
}

/// Chooses the Tencent CDN interval for a coverage window.
#[must_use]
pub fn interval_for_span(span_seconds: i64) -> &'static str {
    const DAY: i64 = 86_400;
    if span_seconds <= DAY {
        "5min"
    } else if span_seconds <= 31 * DAY {
        "hour"
    } else {
        "day"
    }
}

fn format_tencent_time(rfc3339: &str) -> Result<String> {
    let parsed = DateTime::parse_from_rfc3339(rfc3339)
        .map_err(|_| Error::InvalidInput("invalid Tencent CDN time window".to_string()))?;
    Ok(parsed
        .with_timezone(&Utc)
        .format("%Y-%m-%d %H:%M:%S")
        .to_string())
}

/// Converts a Tencent CDN `yyyy-MM-dd HH:mm:ss` UTC time into RFC 3339.
#[must_use]
pub fn cdn_time_to_rfc3339(value: &str) -> String {
    match NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
        Ok(parsed) => parsed
            .and_utc()
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        Err(_) => value.to_owned(),
    }
}

/// Parses `Response.Data[].CdnData[].DetailData[]` for one domain resource.
#[must_use]
pub fn parse_detail_data(envelope: &Value, hostname: &str) -> Vec<(String, i64)> {
    let Some(resources) = envelope.get("Data").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for resource in resources {
        if resource.get("Resource").and_then(Value::as_str) != Some(hostname) {
            continue;
        }
        let Some(groups) = resource.get("CdnData").and_then(Value::as_array) else {
            continue;
        };
        for group in groups {
            let Some(points) = group.get("DetailData").and_then(Value::as_array) else {
                continue;
            };
            for point in points {
                let (Some(time), Some(value)) = (
                    point.get("Time").and_then(Value::as_str),
                    point.get("Value").and_then(Value::as_i64),
                ) else {
                    continue;
                };
                if value >= 0 {
                    out.push((time.to_owned(), value));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;

    #[test]
    fn interval_choice_matches_documented_couplings() {
        assert_eq!(interval_for_span(86_400), "5min");
        assert_eq!(interval_for_span(86_401), "hour");
        assert_eq!(interval_for_span(31 * 86_400), "hour");
        assert_eq!(interval_for_span(31 * 86_400 + 1), "day");
    }

    #[test]
    fn time_conversion_round_trips_in_utc() {
        assert_eq!(
            format_tencent_time("2026-11-26T01:00:00Z").expect("format"),
            "2026-11-26 01:00:00"
        );
        assert_eq!(
            cdn_time_to_rfc3339("2026-11-26 01:00:00"),
            "2026-11-26T01:00:00Z"
        );
    }

    #[test]
    fn parse_detail_data_reads_matching_resource_only() {
        let envelope: Value = json!({
            "Data": [
                {"Resource": "other.example.com", "CdnData": [{"DetailData": [{"Time": "2026-11-26 00:00:00", "Value": 1}]}]},
                {"Resource": "cdn.example.com", "CdnData": [{"Metric": "flux", "DetailData": [
                    {"Time": "2026-11-26 00:00:00", "Value": 10},
                    {"Time": "2026-11-26 00:05:00", "Value": 20}
                ]}]}
            ]
        });
        assert_eq!(
            parse_detail_data(&envelope, "cdn.example.com"),
            [
                ("2026-11-26 00:00:00".to_owned(), 10),
                ("2026-11-26 00:05:00".to_owned(), 20)
            ]
        );
    }

    #[tokio::test]
    async fn describe_metric_uses_cdn_endpoint_tc3_headers_and_payload() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"Response": {"Data": [{"Resource": "cdn.example.com", "CdnData": [{"DetailData": [{"Time": "2026-11-26 00:00:00", "Value": 10}]}]}]}}))
            .expect("response");
        let client = TencentCdnClient::new(
            TencentCloudCredentials::new("AKIDEXAMPLE", "TestSecretKey"),
            transport.clone(),
        );
        let samples = client
            .describe_cdn_metric(
                "flux",
                "cdn.example.com",
                "mainland",
                "2026-11-26T00:00:00Z",
                "2026-11-26T01:00:00Z",
                "5min",
            )
            .await
            .expect("samples");
        assert_eq!(samples, vec![("2026-11-26 00:00:00".to_string(), 10)]);
        let request = transport.last_request().expect("request");
        assert_eq!(request.method, HttpMethod::Post);
        assert_eq!(request.url, CDN_ENDPOINT);
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-TC-Action" && value == ACTION_CDN_DATA)
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-TC-Version" && value == CDN_API_VERSION)
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization"
                    && value.starts_with("TC3-HMAC-SHA256 "))
        );
        let body_text = String::from_utf8(request.body.expect("body")).expect("utf8");
        assert!(body_text.contains("\"StartTime\":\"2026-11-26 00:00:00\""));
        assert!(body_text.contains("\"Area\":\"mainland\""));
        assert!(body_text.contains("\"TimeZone\":\"UTC+00:00\""));
    }
}

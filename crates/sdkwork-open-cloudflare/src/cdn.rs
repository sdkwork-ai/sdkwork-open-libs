//! Cloudflare GraphQL Analytics helpers for CDN usage pulls.

use serde_json::{Value, json};

/// Cloudflare API v4 base URL.
pub const CLOUDFLARE_API_BASE_URL: &str = "https://api.cloudflare.com/client/v4";
/// Cloudflare GraphQL Analytics endpoint.
pub const CLOUDFLARE_GRAPHQL_URL: &str = "https://api.cloudflare.com/client/v4/graphql";

const CDN_USAGE_QUERY: &str = r#"query PullCdnUsage($zoneTag: string, $start: Time, $end: Time, $host: string) {
viewer {
zones(filter: { zoneTag: $zoneTag }) {
httpRequestsAdaptiveGroups(
filter: { datetime_geq: $start, datetime_lt: $end, clientRequestHTTPHost: $host },
limit: 10000
) {
count
dimensions { datetime cacheStatus }
sum { edgeResponseBytes }
}
}
}
}"#;

/// One per-timeslot CDN usage aggregate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudflareCdnUsageGroup {
    /// Timeslot returned in `dimensions.datetime`.
    pub timeslot: String,
    /// Total `edgeResponseBytes`.
    pub egress_bytes: i64,
    /// Total request count.
    pub requests: i64,
    /// `edgeResponseBytes` for `cacheStatus=hit` rows.
    pub cache_hit_bytes: i64,
}

/// Builds the GraphQL request body for one hostname/window pull.
#[must_use]
pub fn cdn_usage_request(zone_id: &str, hostname: &str, start: &str, end: &str) -> Value {
    json!({
        "query": CDN_USAGE_QUERY,
        "variables": {
            "zoneTag": zone_id,
            "start": start,
            "end": end,
            "host": hostname,
        }
    })
}

/// Returns the first GraphQL error message when the response carries an `errors` array.
///
/// An `errors` array without a readable message yields `unknown graphql error`,
/// matching the fail-loud behavior expected by usage pullers.
#[must_use]
pub fn graphql_error_message(root: &Value) -> Option<String> {
    let errors = root.get("errors").and_then(Value::as_array)?;
    Some(
        errors
            .first()
            .and_then(|error| error.get("message"))
            .and_then(Value::as_str)
            .unwrap_or("unknown graphql error")
            .to_owned(),
    )
}

/// Aggregates adaptive groups into per-timeslot egress, request, and cache-hit totals.
///
/// Malformed rows are skipped; `cacheStatus=hit` rows add to `cache_hit_bytes`.
#[must_use]
pub fn parse_cdn_usage_groups(root: &Value) -> Vec<CloudflareCdnUsageGroup> {
    let Some(groups) = root
        .pointer("/data/viewer/zones/0/httpRequestsAdaptiveGroups")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut by_time: std::collections::BTreeMap<String, (i64, i64, i64)> =
        std::collections::BTreeMap::new();
    for group in groups {
        let Some(timeslot) = group
            .pointer("/dimensions/datetime")
            .and_then(Value::as_str)
        else {
            continue;
        };
        let egress = group
            .pointer("/sum/edgeResponseBytes")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let requests = group.get("count").and_then(Value::as_i64).unwrap_or(0);
        let is_hit = group
            .pointer("/dimensions/cacheStatus")
            .and_then(Value::as_str)
            == Some("hit");
        let entry = by_time.entry(timeslot.to_owned()).or_insert((0, 0, 0));
        entry.0 += egress.max(0);
        entry.1 += requests.max(0);
        if is_hit {
            entry.2 += egress.max(0);
        }
    }
    by_time
        .into_iter()
        .map(
            |(timeslot, (egress_bytes, requests, cache_hit_bytes))| CloudflareCdnUsageGroup {
                timeslot,
                egress_bytes,
                requests,
                cache_hit_bytes,
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn request_names_hostname_filter_and_cache_dimension() {
        let body = cdn_usage_request(
            "zone123",
            "cdn.example.com",
            "2026-11-26T00:00:00Z",
            "2026-11-26T01:00:00Z",
        );
        let query = body["query"].as_str().unwrap_or_default();
        assert!(query.contains("httpRequestsAdaptiveGroups"), "{query}");
        assert!(query.contains("clientRequestHTTPHost: $host"), "{query}");
        assert!(query.contains("edgeResponseBytes"), "{query}");
        assert!(query.contains("cacheStatus"), "{query}");
        assert_eq!(body["variables"]["zoneTag"], json!("zone123"));
        assert_eq!(body["variables"]["host"], json!("cdn.example.com"));
    }

    #[test]
    fn groups_aggregate_by_timeslot_and_hit() {
        let root: Value = json!({
            "data": {"viewer": {"zones": [{"httpRequestsAdaptiveGroups": [
                {"count": 10, "dimensions": {"datetime": "2026-11-26T00:00:00Z", "cacheStatus": "hit"}, "sum": {"edgeResponseBytes": 1000}},
                {"count": 5, "dimensions": {"datetime": "2026-11-26T00:00:00Z", "cacheStatus": "miss"}, "sum": {"edgeResponseBytes": 500}},
                {"count": 2, "dimensions": {"datetime": "2026-11-26T01:00:00Z", "cacheStatus": "miss"}, "sum": {"edgeResponseBytes": 250}}
            ]}]}}
        });
        let groups = parse_cdn_usage_groups(&root);
        assert_eq!(
            groups,
            [
                CloudflareCdnUsageGroup {
                    timeslot: "2026-11-26T00:00:00Z".to_owned(),
                    egress_bytes: 1500,
                    requests: 15,
                    cache_hit_bytes: 1000,
                },
                CloudflareCdnUsageGroup {
                    timeslot: "2026-11-26T01:00:00Z".to_owned(),
                    egress_bytes: 250,
                    requests: 2,
                    cache_hit_bytes: 0,
                }
            ]
        );
    }

    #[test]
    fn graphql_errors_are_reported_but_empty_payloads_are_not() {
        assert_eq!(graphql_error_message(&json!({})), None);
        assert_eq!(
            graphql_error_message(&json!({"errors": [{"message": "rate limited"}]})),
            Some("rate limited".to_owned())
        );
        assert_eq!(
            graphql_error_message(&json!({"errors": []})),
            Some("unknown graphql error".to_owned())
        );
    }
}

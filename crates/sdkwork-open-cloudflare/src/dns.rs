//! Cloudflare DNS API v4 endpoint, payload, and response helpers.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::cdn::CLOUDFLARE_API_BASE_URL;

/// Cloudflare API v4 base URL.
pub const CLOUDFLARE_DEFAULT_BASE_URL: &str = CLOUDFLARE_API_BASE_URL;
/// Short TXT TTL used for DNS-01 challenge records.
pub const CHALLENGE_TTL_SECONDS: u32 = 120;
/// Maximum number of zones requested for an apex-name lookup.
pub const MAX_ZONE_LIST_ENTRIES: usize = 50;
/// `per_page` ceiling for Cloudflare DNS record listing.
pub const CLOUDFLARE_RECORD_PAGE_ROWS: usize = 100;
/// Fail-loud bound for a single zone's DNS record inventory.
pub const CLOUDFLARE_RECORD_INVENTORY_LIMIT: usize = 5_000;

const QUERY_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

fn encode_query_component(value: &str) -> String {
    utf8_percent_encode(value, QUERY_COMPONENT).to_string()
}

/// Builds the exact zone-by-name lookup URL.
#[must_use]
pub fn zone_lookup_url(base_url: &str, zone_apex: &str) -> String {
    format!(
        "{}/zones?name={}&per_page={MAX_ZONE_LIST_ENTRIES}",
        base_url.trim_end_matches('/'),
        encode_query_component(zone_apex)
    )
}

/// Builds the exact TXT duplicate lookup URL (owner and value both exact).
#[must_use]
pub fn find_txt_record_url(
    base_url: &str,
    zone_id: &str,
    record_name: &str,
    record_value: &str,
) -> String {
    format!(
        "{}/zones/{zone_id}/dns_records?type=TXT&name={}&content={}&per_page=5",
        base_url.trim_end_matches('/'),
        encode_query_component(record_name),
        encode_query_component(record_value)
    )
}

/// Builds one DNS record inventory page URL.
#[must_use]
pub fn record_inventory_url(base_url: &str, zone_id: &str, page: u32) -> String {
    format!(
        "{}/zones/{zone_id}/dns_records?per_page={CLOUDFLARE_RECORD_PAGE_ROWS}&page={page}",
        base_url.trim_end_matches('/')
    )
}

/// Builds the DNS record collection URL or one record URL.
#[must_use]
pub fn record_url(base_url: &str, zone_id: &str, record_ref: Option<&str>) -> String {
    let base = base_url.trim_end_matches('/');
    match record_ref {
        Some(record_ref) => format!("{base}/zones/{zone_id}/dns_records/{record_ref}"),
        None => format!("{base}/zones/{zone_id}/dns_records"),
    }
}

/// Builds the JSON body for a DNS record write. Cloudflare's `ttl: 1` means auto.
#[must_use]
pub fn record_write_payload(
    record_type: &str,
    name: &str,
    content: &str,
    ttl_seconds: Option<u32>,
    priority: Option<u32>,
) -> Value {
    let mut payload = json!({
        "type": record_type,
        "name": name,
        "content": content,
        "ttl": ttl_seconds.unwrap_or(1),
    });
    if let Some(priority) = priority {
        payload["priority"] = json!(priority);
    }
    payload
}

/// Top-level Cloudflare API error entry.
#[derive(Debug, Default, Deserialize)]
pub struct ApiError {
    /// Cloudflare error code.
    #[serde(default)]
    pub code: i64,
    /// Human-readable error message.
    #[serde(default)]
    pub message: String,
}

/// Zone list response envelope.
#[derive(Debug, Deserialize)]
pub struct ZoneListResponse {
    /// Whether Cloudflare accepted the request.
    pub success: bool,
    /// Zones returned by the lookup.
    #[serde(default)]
    pub result: Vec<ZoneEntry>,
    /// Cloudflare API errors.
    #[serde(default)]
    pub errors: Vec<ApiError>,
}

/// One zone returned by a zone lookup.
#[derive(Debug, Deserialize)]
pub struct ZoneEntry {
    /// Zone identifier.
    pub id: String,
    /// Zone apex name.
    pub name: String,
}

/// Create-response envelope with one record row.
#[derive(Debug, Deserialize)]
pub struct RecordResponse {
    /// Whether Cloudflare accepted the request.
    pub success: bool,
    /// Created record row when present.
    #[serde(default)]
    pub result: Option<RecordEntry>,
    /// Cloudflare API errors.
    #[serde(default)]
    pub errors: Vec<ApiError>,
}

/// One full-record write (create or replace) response envelope.
#[derive(Debug, Deserialize)]
pub struct RecordWriteResponse {
    /// Whether Cloudflare accepted the request.
    pub success: bool,
    /// Written record row when present.
    #[serde(default)]
    pub result: Option<RecordWriteEntry>,
    /// Cloudflare API errors.
    #[serde(default)]
    pub errors: Vec<ApiError>,
}

/// One record row answered by a create or replace.
#[derive(Debug, Default, Deserialize)]
pub struct RecordWriteEntry {
    /// Provider record identifier.
    #[serde(default)]
    pub id: String,
    /// Absolute record owner name.
    #[serde(default)]
    pub name: Option<String>,
    /// Record type (`TXT`, `A`, ...).
    #[serde(rename = "type", default)]
    pub record_type: Option<String>,
    /// Record content.
    #[serde(default)]
    pub content: Option<String>,
    /// Record TTL in seconds.
    #[serde(default)]
    pub ttl: Option<i64>,
    /// Record priority when the type carries one.
    #[serde(default)]
    pub priority: Option<i64>,
}

/// One row of the duplicate-record lookup.
#[derive(Debug, Deserialize)]
pub struct RecordEntry {
    /// Provider record identifier.
    pub id: String,
}

/// One page of the duplicate-record lookup.
#[derive(Debug, Deserialize)]
pub struct RecordListResponse {
    /// Whether Cloudflare accepted the request.
    pub success: bool,
    /// Matching records.
    #[serde(default)]
    pub result: Vec<RecordEntry>,
    /// Cloudflare API errors.
    #[serde(default)]
    pub errors: Vec<ApiError>,
}

/// One full `dns_records` page of the inventory read.
#[derive(Debug, Default, Deserialize)]
pub struct RecordInventoryEntry {
    /// Provider record identifier.
    #[serde(default)]
    pub id: String,
    /// Absolute record owner name.
    #[serde(default)]
    pub name: Option<String>,
    /// Record type (`TXT`, `A`, ...).
    #[serde(rename = "type", default)]
    pub record_type: Option<String>,
    /// Record content.
    #[serde(default)]
    pub content: Option<String>,
    /// Record TTL in seconds.
    #[serde(default)]
    pub ttl: Option<i64>,
    /// Record priority when the type carries one.
    #[serde(default)]
    pub priority: Option<i64>,
}

/// One page of the DNS record inventory response.
#[derive(Debug, Deserialize)]
pub struct RecordInventoryResponse {
    /// Whether Cloudflare accepted the request.
    pub success: bool,
    /// Records on this page.
    #[serde(default)]
    pub result: Vec<RecordInventoryEntry>,
    /// Pagination metadata.
    #[serde(default)]
    pub result_info: Option<ResultInfo>,
    /// Cloudflare API errors.
    #[serde(default)]
    pub errors: Vec<ApiError>,
}

/// Pagination metadata returned by Cloudflare list endpoints.
#[derive(Debug, Deserialize)]
pub struct ResultInfo {
    /// Total number of pages available.
    #[serde(default)]
    pub total_pages: Option<u32>,
}

/// Minimal success/error response envelope.
#[derive(Debug, Deserialize)]
pub struct BaseResponse {
    /// Whether Cloudflare accepted the request.
    pub success: bool,
    /// Cloudflare API errors.
    #[serde(default)]
    pub errors: Vec<ApiError>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn urls_encode_query_values_and_paths() {
        let base = "https://api.example.test/client/v4/";
        assert_eq!(
            zone_lookup_url(base, "example.com"),
            "https://api.example.test/client/v4/zones?name=example.com&per_page=50"
        );
        assert_eq!(
            find_txt_record_url(base, "zone-1", "_acme-challenge.example.com", "abc +=&"),
            "https://api.example.test/client/v4/zones/zone-1/dns_records?type=TXT&name=_acme-challenge.example.com&content=abc%20%2B%3D%26&per_page=5"
        );
        assert_eq!(
            record_inventory_url(base, "zone-1", 3),
            "https://api.example.test/client/v4/zones/zone-1/dns_records?per_page=100&page=3"
        );
        assert_eq!(
            record_url(base, "zone-1", None),
            "https://api.example.test/client/v4/zones/zone-1/dns_records"
        );
        assert_eq!(
            record_url(base, "zone-1", Some("rec-1")),
            "https://api.example.test/client/v4/zones/zone-1/dns_records/rec-1"
        );
    }

    #[test]
    fn write_payload_defaults_to_auto_ttl_and_keeps_priority_when_present() {
        assert_eq!(
            record_write_payload("TXT", "_acme-challenge", "value", None, None),
            json!({"type": "TXT", "name": "_acme-challenge", "content": "value", "ttl": 1})
        );
        assert_eq!(
            record_write_payload("MX", "example.com", "mail.example.com", Some(600), Some(10)),
            json!({"type": "MX", "name": "example.com", "content": "mail.example.com", "ttl": 600, "priority": 10})
        );
    }

    #[test]
    fn response_envelopes_deserialize_cloudflare_shapes() -> Result<(), Box<dyn std::error::Error>>
    {
        let inventory: RecordInventoryResponse = serde_json::from_value(json!({
            "success": true,
            "result": [{"id": "r1", "name": "a.example.com", "type": "TXT", "content": "v", "ttl": 120}],
            "result_info": {"total_pages": 2}
        }))?;
        assert!(inventory.success);
        assert_eq!(inventory.result.len(), 1);
        assert_eq!(inventory.result[0].record_type.as_deref(), Some("TXT"));
        assert_eq!(
            inventory.result_info.and_then(|info| info.total_pages),
            Some(2)
        );
        let base: BaseResponse = serde_json::from_value(json!({
            "success": false,
            "errors": [{"code": 10000, "message": "authentication error"}]
        }))?;
        assert!(!base.success);
        assert_eq!(base.errors[0].code, 10_000);
        assert_eq!(base.errors[0].message, "authentication error");
        Ok(())
    }
}

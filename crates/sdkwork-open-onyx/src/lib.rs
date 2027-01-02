//! Onyx unified-search REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;

/// Builds the Onyx health endpoint URL.
#[must_use]
pub fn health_url(base_url: &str) -> String {
    format!("{}/health", base_url.trim_end_matches('/'))
}

/// Builds the Onyx unified-search endpoint URL.
#[must_use]
pub fn search_url(base_url: &str) -> String {
    format!("{}/search", base_url.trim_end_matches('/'))
}

/// Builds the Onyx open-urls endpoint URL.
#[must_use]
pub fn open_urls_url(base_url: &str) -> String {
    format!("{}/open_urls", base_url.trim_end_matches('/'))
}

/// Builds the Onyx unified-search request body.
#[must_use]
pub fn search_body(query: &str) -> Value {
    json!({
        "query": query,
        "skip_query_expansion": false,
    })
}

/// Builds the Onyx open-urls request body.
#[must_use]
pub fn open_urls_body(url: &str) -> Value {
    json!({
        "urls": [url],
    })
}

/// Returns whether `url` parses as an `https` URL.
#[must_use]
pub fn is_https_url(url: &str) -> bool {
    Url::parse(url).is_ok_and(|parsed| parsed.scheme() == "https")
}

/// Encodes an Onyx URL document id (`url:{url}`).
#[must_use]
pub fn encode_url_document_id(url: &str) -> String {
    format!("url:{url}")
}

/// Decodes an Onyx URL document id into its URL.
#[must_use]
pub fn decode_url_document_id(document_id: &str) -> Option<String> {
    document_id.strip_prefix("url:").map(str::to_string)
}

/// Parsed Onyx unified-search response.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OnyxSearchResponse {
    /// Search results in vendor order.
    #[serde(default)]
    pub results: Vec<OnyxSearchResult>,
    /// Vendor error text when reported.
    pub error: Option<String>,
}

/// One Onyx unified-search result.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OnyxSearchResult {
    /// Result title.
    pub title: Option<String>,
    /// Result URL.
    pub url: Option<String>,
    /// Result text content.
    pub content: Option<String>,
    /// Vendor source type.
    #[serde(rename = "source_type")]
    pub source_type: Option<String>,
}

/// Parsed Onyx open-urls response.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OnyxOpenUrlsResponse {
    /// Opened documents in vendor order.
    #[serde(default)]
    pub results: Vec<OnyxOpenUrlResult>,
    /// Vendor error text when reported.
    pub error: Option<String>,
}

/// One Onyx opened URL result.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OnyxOpenUrlResult {
    /// Opened document title.
    pub title: Option<String>,
    /// Opened document content.
    pub content: Option<String>,
}

/// One normalized Onyx search hit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnyxHit {
    /// Document-local identifier (`url:{url}` when a URL exists, else `unknown`).
    pub local_document_id: String,
    /// Document title, falling back to the URL.
    pub title: String,
    /// Result text content.
    pub snippet: String,
    /// Result URL when non-empty.
    pub source_uri: Option<String>,
}

/// One normalized Onyx opened URL document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnyxUrlDocument {
    /// Document-local identifier (`url:{url}`).
    pub local_document_id: String,
    /// Document title, falling back to the requested URL.
    pub title: String,
    /// Opened document content.
    pub content: String,
    /// Requested document URL.
    pub source_uri: String,
}

/// Parses an Onyx unified-search response payload.
///
/// # Errors
///
/// Returns a deserialization error when the payload does not match the response shape.
pub fn parse_search_response(value: &Value) -> Result<OnyxSearchResponse, serde_json::Error> {
    serde_json::from_value(value.clone())
}

/// Parses an Onyx open-urls response payload.
///
/// # Errors
///
/// Returns a deserialization error when the payload does not match the response shape.
pub fn parse_open_urls_response(value: &Value) -> Result<OnyxOpenUrlsResponse, serde_json::Error> {
    serde_json::from_value(value.clone())
}

/// Maps an Onyx search result to its normalized hit.
#[must_use]
pub fn map_search_result_to_hit(result: OnyxSearchResult) -> OnyxHit {
    let url = result.url.unwrap_or_default();
    let title = result.title.unwrap_or_else(|| url.clone());
    let local_document_id = if url.is_empty() {
        "unknown".to_string()
    } else {
        encode_url_document_id(&url)
    };
    OnyxHit {
        local_document_id,
        title,
        snippet: result.content.unwrap_or_default(),
        source_uri: if url.is_empty() { None } else { Some(url) },
    }
}

/// Maps an Onyx opened URL result to its normalized document.
#[must_use]
pub fn map_open_url_result(url: &str, result: OnyxOpenUrlResult) -> OnyxUrlDocument {
    let title = result.title.unwrap_or_else(|| url.to_string());
    OnyxUrlDocument {
        local_document_id: encode_url_document_id(url),
        title,
        content: result.content.unwrap_or_default(),
        source_uri: url.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn builds_endpoint_urls() {
        assert_eq!(
            health_url("https://onyx.example/"),
            "https://onyx.example/health"
        );
        assert_eq!(
            search_url("https://onyx.example"),
            "https://onyx.example/search"
        );
        assert_eq!(
            open_urls_url("https://onyx.example/"),
            "https://onyx.example/open_urls"
        );
    }

    #[test]
    fn builds_request_bodies() {
        let body = search_body("reset");
        assert_eq!(body["query"], json!("reset"));
        assert_eq!(body["skip_query_expansion"], json!(false));
        let body = open_urls_body("https://example.com/doc");
        assert_eq!(body["urls"], json!(["https://example.com/doc"]));
    }

    #[test]
    fn detects_https_urls() {
        assert!(!is_https_url("http://example.com/doc"));
        assert!(!is_https_url("file:///etc/passwd"));
        assert!(!is_https_url("not a url"));
        assert!(is_https_url("https://example.com/doc"));
    }

    #[test]
    fn url_document_ids_round_trip() {
        let url = "https://example.com/doc";
        let encoded = encode_url_document_id(url);
        assert_eq!(decode_url_document_id(&encoded).as_deref(), Some(url));
        assert!(decode_url_document_id("other").is_none());
    }

    #[test]
    fn parses_search_results_and_maps_scoped_ids() -> Result<(), serde_json::Error> {
        let root = json!({
            "results": [{
                "title": "Reset Okta",
                "url": "https://example.com/okta",
                "content": "reset steps",
                "source_type": "web"
            }],
            "error": null
        });
        let parsed = parse_search_response(&root)?;
        assert!(parsed.error.is_none());
        assert_eq!(parsed.results.len(), 1);
        assert_eq!(parsed.results[0].source_type.as_deref(), Some("web"));
        let hit = map_search_result_to_hit(parsed.results[0].clone());
        assert_eq!(hit.local_document_id, "url:https://example.com/okta");
        assert_eq!(hit.title, "Reset Okta");
        assert_eq!(hit.snippet, "reset steps");
        assert_eq!(hit.source_uri.as_deref(), Some("https://example.com/okta"));
        Ok(())
    }

    #[test]
    fn maps_missing_search_fields_to_empty_fallbacks() {
        let titled = map_search_result_to_hit(OnyxSearchResult {
            title: None,
            url: Some("https://example.com/doc".to_string()),
            content: None,
            source_type: None,
        });
        assert_eq!(titled.title, "https://example.com/doc");
        assert!(titled.snippet.is_empty());
        assert_eq!(titled.local_document_id, "url:https://example.com/doc");

        let empty = map_search_result_to_hit(OnyxSearchResult {
            title: None,
            url: None,
            content: None,
            source_type: None,
        });
        assert_eq!(empty.local_document_id, "unknown");
        assert!(empty.title.is_empty());
        assert!(empty.source_uri.is_none());
    }

    #[test]
    fn exposes_vendor_search_error_and_parses_open_urls() -> Result<(), serde_json::Error> {
        let failed = parse_search_response(&json!({"error": "boom"}))?;
        assert_eq!(failed.error.as_deref(), Some("boom"));
        assert!(failed.results.is_empty());

        let payload = json!({
            "results": [{
                "title": "Reset Okta",
                "content": "reset steps"
            }],
            "error": null
        });
        let parsed = parse_open_urls_response(&payload)?;
        assert_eq!(parsed.results.len(), 1);
        let document = map_open_url_result("https://example.com/okta", parsed.results[0].clone());
        assert_eq!(document.local_document_id, "url:https://example.com/okta");
        assert_eq!(document.title, "Reset Okta");
        assert_eq!(document.content, "reset steps");
        assert_eq!(document.source_uri, "https://example.com/okta");
        Ok(())
    }

    #[test]
    fn maps_open_url_fallbacks_to_requested_url() -> Result<(), serde_json::Error> {
        let parsed = parse_open_urls_response(&json!({"results": [{}]}))?;
        assert_eq!(parsed.results.len(), 1);
        let document = map_open_url_result("https://example.com/doc", parsed.results[0].clone());
        assert_eq!(document.title, "https://example.com/doc");
        assert!(document.content.is_empty());
        Ok(())
    }
}

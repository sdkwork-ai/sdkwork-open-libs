//! SearXNG JSON search API request and response helpers.

use std::fmt;

use serde::Deserialize;

use crate::{WebSearchHit, is_safe_public_url, normalize_snippet};

/// SearXNG JSON search path appended to a configured instance base URL.
pub const SEARXNG_SEARCH_PATH: &str = "/search";

/// Error returned when a SearXNG base URL is not an HTTP(S) URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearxngUrlError {
    /// The configured base URL did not start with `http://` or `https://`.
    UnsupportedBaseUrl,
}

impl fmt::Display for SearxngUrlError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedBaseUrl => {
                write!(formatter, "searxng base url must use http or https")
            }
        }
    }
}

impl std::error::Error for SearxngUrlError {}

/// Builds a SearXNG JSON search URL for one query.
///
/// # Errors
///
/// Returns [`SearxngUrlError::UnsupportedBaseUrl`] when `base_url` is not HTTP(S).
pub fn search_url(base_url: &str, query: &str) -> Result<String, SearxngUrlError> {
    let base_url = base_url.trim_end_matches('/');
    if !base_url.starts_with("http://") && !base_url.starts_with("https://") {
        return Err(SearxngUrlError::UnsupportedBaseUrl);
    }
    Ok(format!(
        "{base_url}{SEARXNG_SEARCH_PATH}?format=json&q={}",
        urlencoding::encode(query)
    ))
}

/// Parses a SearXNG JSON search response into normalized hits.
///
/// # Errors
///
/// Returns the JSON decode error when the payload is not a valid SearXNG search response.
pub fn parse_search_response(
    bytes: &[u8],
    top_k: usize,
) -> Result<Vec<WebSearchHit>, serde_json::Error> {
    let payload = serde_json::from_slice::<SearxngResponse>(bytes)?;
    let mut hits = Vec::new();
    for result in payload.results.unwrap_or_default() {
        let Some(url) = result.url.filter(|value| is_safe_public_url(value)) else {
            continue;
        };
        let title = result
            .title
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| url.clone());
        let snippet = result
            .content
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if snippet.is_empty() {
            continue;
        }
        hits.push(WebSearchHit {
            title,
            url,
            snippet: normalize_snippet(&snippet),
        });
        if hits.len() >= top_k {
            break;
        }
    }
    Ok(hits)
}

#[derive(Debug, Deserialize)]
struct SearxngResponse {
    results: Option<Vec<SearxngResult>>,
}

#[derive(Debug, Deserialize)]
struct SearxngResult {
    url: Option<String>,
    title: Option<String>,
    content: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_search_url_and_rejects_non_http_base() {
        let built = search_url("https://search.example/", "a b");
        assert!(built.is_ok());
        if let Ok(url) = built {
            assert_eq!(url, "https://search.example/search?format=json&q=a%20b");
        }
        assert_eq!(
            search_url("ftp://search.example", "q"),
            Err(SearxngUrlError::UnsupportedBaseUrl)
        );
    }

    #[test]
    fn parses_results_and_skips_unsafe_or_empty_entries() {
        let payload = r#"{"results":[
            {"url":"https://example.com/a","title":"A","content":"Alpha   beta"},
            {"url":"javascript:alert(1)","title":"Bad","content":"bad"},
            {"url":"https://example.com/empty","title":"Empty","content":"   "},
            {"url":"https://example.com/b","title":"  ","content":"Beta"}
        ]}"#;
        let parsed = parse_search_response(payload.as_bytes(), 5);
        assert!(parsed.is_ok());
        if let Ok(hits) = parsed {
            assert_eq!(hits.len(), 2);
            assert_eq!(hits[0].snippet, "Alpha beta");
            assert_eq!(hits[1].title, "https://example.com/b");
        }
    }

    #[test]
    fn stops_at_top_k() {
        let payload = r#"{"results":[
            {"url":"https://example.com/1","title":"One","content":"first"},
            {"url":"https://example.com/2","title":"Two","content":"second"},
            {"url":"https://example.com/3","title":"Three","content":"third"}
        ]}"#;
        let parsed = parse_search_response(payload.as_bytes(), 2);
        assert!(parsed.is_ok());
        if let Ok(hits) = parsed {
            assert_eq!(hits.len(), 2);
            assert_eq!(hits[1].url, "https://example.com/2");
        }
    }
}

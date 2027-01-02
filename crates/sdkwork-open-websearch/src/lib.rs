//! Public web search protocol helpers for DuckDuckGo and SearXNG.
//!
//! Endpoint construction, response parsing, and hit normalization live here so
//! consumers keep transport, retries, feature switches, and ranking policy.

#![warn(missing_docs)]

pub mod duckduckgo;
pub mod searxng;

/// One normalized public web search result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebSearchHit {
    /// Result title shown to the caller.
    pub title: String,
    /// Result URL.
    pub url: String,
    /// Short plain-text snippet.
    pub snippet: String,
}

/// Collapses whitespace and truncates a snippet to the shared display budget.
#[must_use]
pub fn normalize_snippet(value: &str) -> String {
    let normalized = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() <= 220 {
        return normalized;
    }
    normalized.chars().take(217).collect::<String>() + "..."
}

pub(crate) fn is_safe_public_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("https://") || trimmed.starts_with("http://")
}

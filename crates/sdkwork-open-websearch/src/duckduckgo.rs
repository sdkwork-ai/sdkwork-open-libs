//! DuckDuckGo Instant Answer API request and response helpers.

use serde::Deserialize;

use crate::{WebSearchHit, is_safe_public_url, normalize_snippet};

/// DuckDuckGo Instant Answer API endpoint.
pub const DUCKDUCKGO_INSTANT_ANSWER_ENDPOINT: &str = "https://api.duckduckgo.com/";

/// Builds a DuckDuckGo Instant Answer JSON request URL for one query.
#[must_use]
pub fn instant_answer_url(query: &str) -> String {
    format!(
        "{DUCKDUCKGO_INSTANT_ANSWER_ENDPOINT}?q={}&format=json&no_redirect=1&no_html=1",
        urlencoding::encode(query)
    )
}

/// Parses a DuckDuckGo Instant Answer JSON response into normalized hits.
///
/// # Errors
///
/// Returns the JSON decode error when the payload is not a valid Instant Answer response.
pub fn parse_instant_answer_response(
    bytes: &[u8],
    top_k: usize,
) -> Result<Vec<WebSearchHit>, serde_json::Error> {
    let payload = serde_json::from_slice::<DuckDuckGoResponse>(bytes)?;
    Ok(collect_hits(payload, top_k))
}

fn collect_hits(payload: DuckDuckGoResponse, top_k: usize) -> Vec<WebSearchHit> {
    let mut hits = Vec::new();

    if let (Some(abstract_text), Some(url)) = (
        payload
            .abstract_text
            .filter(|value| !value.trim().is_empty()),
        payload
            .abstract_url
            .filter(|value| is_safe_public_url(value)),
    ) {
        let title = payload
            .heading
            .filter(|value| !value.trim().is_empty())
            .or(payload.abstract_source)
            .unwrap_or_else(|| "Web summary".to_string());
        hits.push(WebSearchHit {
            title,
            url,
            snippet: normalize_snippet(&abstract_text),
        });
    }

    for topic in flatten_topics(payload.related_topics) {
        if hits.len() >= top_k {
            break;
        }
        let Some(url) = topic.first_url.filter(|value| is_safe_public_url(value)) else {
            continue;
        };
        let text = topic.text.unwrap_or_default();
        let snippet = text.split(" - ").nth(1).unwrap_or("").trim().to_string();
        if snippet.is_empty() {
            continue;
        }
        let title = text
            .split(" - ")
            .next()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| url.clone());
        if hits.iter().any(|hit| hit.url == url) {
            continue;
        }
        hits.push(WebSearchHit {
            title,
            url,
            snippet: normalize_snippet(&snippet),
        });
    }

    hits
}

fn flatten_topics(topics: Vec<DuckDuckGoTopic>) -> Vec<DuckDuckGoTopic> {
    let mut flattened = Vec::new();
    for topic in topics {
        if let Some(nested) = topic.topics {
            flattened.extend(nested);
        } else {
            flattened.push(topic);
        }
    }
    flattened
}

#[derive(Debug, Deserialize)]
struct DuckDuckGoResponse {
    #[serde(rename = "Abstract")]
    abstract_text: Option<String>,
    #[serde(rename = "AbstractURL")]
    abstract_url: Option<String>,
    #[serde(rename = "AbstractSource")]
    abstract_source: Option<String>,
    #[serde(rename = "Heading")]
    heading: Option<String>,
    #[serde(rename = "RelatedTopics")]
    related_topics: Vec<DuckDuckGoTopic>,
}

#[derive(Debug, Deserialize)]
struct DuckDuckGoTopic {
    #[serde(rename = "Text")]
    text: Option<String>,
    #[serde(rename = "FirstURL")]
    first_url: Option<String>,
    #[serde(rename = "Topics")]
    topics: Option<Vec<DuckDuckGoTopic>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_instant_answer_url_with_encoded_query() {
        let url = instant_answer_url("rust lang");
        assert!(url.starts_with("https://api.duckduckgo.com/?q=rust%20lang&"));
        assert!(url.contains("format=json"));
        assert!(url.contains("no_redirect=1"));
        assert!(url.contains("no_html=1"));
    }

    #[test]
    fn parses_abstract_and_deduplicates_related_topics() {
        let payload = r#"{
            "Abstract":"Summary text",
            "AbstractURL":"https://example.com/a",
            "AbstractSource":"Example",
            "Heading":"Example heading",
            "RelatedTopics":[{"Text":"Example heading - More detail","FirstURL":"https://example.com/a"}]
        }"#;
        let parsed = parse_instant_answer_response(payload.as_bytes(), 5);
        assert!(parsed.is_ok());
        if let Ok(hits) = parsed {
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].url, "https://example.com/a");
            assert_eq!(hits[0].snippet, "Summary text");
        }
    }

    #[test]
    fn flattens_nested_topics_and_skips_unsafe_urls() {
        let payload = r#"{
            "RelatedTopics":[
                {"Topics":[
                    {"Text":"Nested - nested detail","FirstURL":"https://example.com/nested"},
                    {"Text":"Unsafe - ignored","FirstURL":"javascript:alert(1)"}
                ]},
                {"Text":"Plain - plain detail","FirstURL":"http://example.com/plain"}
            ]
        }"#;
        let parsed = parse_instant_answer_response(payload.as_bytes(), 5);
        assert!(parsed.is_ok());
        if let Ok(hits) = parsed {
            assert_eq!(hits.len(), 2);
            assert_eq!(hits[0].title, "Nested");
            assert_eq!(hits[1].url, "http://example.com/plain");
        }
    }
}

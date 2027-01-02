//! AnythingLLM workspace REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

/// Maximum accepted workspace slug length.
pub const WORKSPACE_SLUG_MAX_LEN: usize = 256;

const PATH_SEGMENT_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'%')
    .add(b'/');

/// One parsed AnythingLLM vector-search hit.
#[derive(Clone, Debug, PartialEq)]
pub struct AnythingLlmHit {
    /// Document-local identifier (`title#chunkId`).
    pub local_document_id: String,
    /// Title derived from metadata, falling back to the chunk id.
    pub title: String,
    /// Chunk content.
    pub snippet: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
    /// Source URL derived from metadata.
    pub source_uri: Option<String>,
}

fn encode_path_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT_ENCODE_SET).to_string()
}

fn is_valid_workspace_slug(value: &str) -> bool {
    if value.is_empty() || value.len() > WORKSPACE_SLUG_MAX_LEN || value == "." || value == ".." {
        return false;
    }
    value.bytes().all(|byte| {
        matches!(
            byte,
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b':' | b'-'
        )
    })
}

/// Builds the AnythingLLM workspace URL.
///
/// # Errors
///
/// Returns a validation message when the workspace slug is unsafe.
pub fn workspace_url(base_url: &str, workspace_slug: &str) -> Result<String, String> {
    if !is_valid_workspace_slug(workspace_slug) {
        return Err("AnythingLLM workspace slug must match [A-Za-z0-9._:-]{1,256}".to_string());
    }
    Ok(format!(
        "{}/api/v1/workspace/{}",
        base_url.trim_end_matches('/'),
        encode_path_segment(workspace_slug)
    ))
}

/// Builds the AnythingLLM vector-search URL.
///
/// # Errors
///
/// Returns a validation message when the workspace slug is unsafe.
pub fn vector_search_url(base_url: &str, workspace_slug: &str) -> Result<String, String> {
    if !is_valid_workspace_slug(workspace_slug) {
        return Err("AnythingLLM workspace slug must match [A-Za-z0-9._:-]{1,256}".to_string());
    }
    Ok(format!(
        "{}/api/v1/workspace/{}/vector-search",
        base_url.trim_end_matches('/'),
        encode_path_segment(workspace_slug)
    ))
}

/// Builds the AnythingLLM vector-search request body.
#[must_use]
pub fn vector_search_body(query: &str, top_k: u32) -> Value {
    json!({
        "query": query,
        "topN": top_k,
        "scoreThreshold": 0.0,
    })
}

/// Parses AnythingLLM vector-search hits.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_vector_search_hits(value: &Value) -> Result<Vec<AnythingLlmHit>, serde_json::Error> {
    let payload: AnythingLlmVectorSearchResponse = serde_json::from_value(value.clone())?;
    Ok(payload
        .results
        .into_iter()
        .map(|result| {
            let chunk_id = result.id;
            let title = result
                .metadata
                .as_ref()
                .and_then(|metadata| metadata.title.clone())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| chunk_id.clone());
            let local_document_id = format!("{title}#{chunk_id}");
            let source_uri = result
                .metadata
                .as_ref()
                .and_then(|metadata| metadata.url.clone())
                .filter(|value| !value.is_empty());
            AnythingLlmHit {
                local_document_id,
                title,
                snippet: result.text.unwrap_or_default(),
                score: result.score,
                source_uri,
            }
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct AnythingLlmVectorSearchResponse {
    #[serde(default)]
    results: Vec<AnythingLlmVectorResult>,
}

#[derive(Debug, Deserialize)]
struct AnythingLlmVectorResult {
    id: String,
    text: Option<String>,
    score: Option<f64>,
    metadata: Option<AnythingLlmVectorMetadata>,
}

#[derive(Debug, Deserialize)]
struct AnythingLlmVectorMetadata {
    title: Option<String>,
    url: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validates_workspace_slugs_and_builds_urls_and_body() {
        assert_eq!(
            workspace_url("https://anythingllm.example/", "ws-1").unwrap_or_default(),
            "https://anythingllm.example/api/v1/workspace/ws-1"
        );
        assert_eq!(
            vector_search_url("https://anythingllm.example", "ws-1").unwrap_or_default(),
            "https://anythingllm.example/api/v1/workspace/ws-1/vector-search"
        );
        let body = vector_search_body("hello", 4);
        assert_eq!(body["query"], json!("hello"));
        assert_eq!(body["topN"], json!(4));
        assert_eq!(body["scoreThreshold"], json!(0.0));
        assert!(workspace_url("https://anythingllm.example", "../x").is_err());
        assert!(vector_search_url("https://anythingllm.example", "a/b").is_err());
    }

    #[test]
    fn parses_hits_with_metadata_defaults() -> Result<(), serde_json::Error> {
        let root = json!({"results": [
            {
                "id": "chunk-1",
                "text": "workspace snippet",
                "score": 0.82,
                "metadata": {"title": "Policy Doc", "url": "file://policy.txt"}
            },
            {"id": "chunk-2", "text": "second"}
        ]});
        let hits = parse_vector_search_hits(&root)?;
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].local_document_id, "Policy Doc#chunk-1");
        assert_eq!(hits[0].title, "Policy Doc");
        assert_eq!(hits[0].snippet, "workspace snippet");
        assert_eq!(hits[0].score, Some(0.82));
        assert_eq!(hits[0].source_uri.as_deref(), Some("file://policy.txt"));
        assert_eq!(hits[1].local_document_id, "chunk-2#chunk-2");
        assert_eq!(hits[1].title, "chunk-2");
        assert_eq!(hits[1].source_uri, None);
        Ok(())
    }
}

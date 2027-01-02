//! Flowise document-store REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// Maximum accepted store id length.
pub const STORE_ID_MAX_LEN: usize = 256;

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

/// One parsed Flowise retrieval hit.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowiseHit {
    /// Document-local identifier (`title#chunkId`).
    pub local_document_id: String,
    /// Title derived from metadata, falling back to `document`.
    pub title: String,
    /// Chunk content.
    pub snippet: String,
    /// Similarity score from metadata or a positional fallback.
    pub score: Option<f64>,
    /// Source URI derived from metadata source/url.
    pub source_uri: Option<String>,
}

fn encode_path_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT_ENCODE_SET).to_string()
}

fn is_valid_store_id(value: &str) -> bool {
    if value.is_empty() || value.len() > STORE_ID_MAX_LEN || value == "." || value == ".." {
        return false;
    }
    value.bytes().all(|byte| {
        matches!(
            byte,
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b':' | b'-'
        )
    })
}

/// Builds the Flowise document-store URL.
///
/// # Errors
///
/// Returns a validation message when the store id is unsafe.
pub fn store_url(base_url: &str, store_id: &str) -> Result<String, String> {
    if !is_valid_store_id(store_id) {
        return Err("Flowise store id must match [A-Za-z0-9._:-]{1,256}".to_string());
    }
    Ok(format!(
        "{}/api/v1/document-store/store/{}",
        base_url.trim_end_matches('/'),
        encode_path_segment(store_id)
    ))
}

/// Builds the Flowise vector-store query URL.
#[must_use]
pub fn query_vector_url(base_url: &str) -> String {
    format!(
        "{}/api/v1/document-store/vectorstore/query",
        base_url.trim_end_matches('/')
    )
}

/// Builds the Flowise vector-store query request body.
#[must_use]
pub fn query_vector_body(store_id: &str, query: &str) -> Value {
    json!({
        "storeId": store_id,
        "query": query,
    })
}

/// Computes the 16-hex-character content-derived chunk id.
#[must_use]
pub fn chunk_id_from_content(content: &str) -> String {
    let digest = Sha256::digest(content.as_bytes());
    hex::encode(digest)[..16].to_string()
}

/// Parses Flowise vector-query hits, limited to `top_k`.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_vector_query_hits(
    value: &Value,
    top_k: u32,
) -> Result<Vec<FlowiseHit>, serde_json::Error> {
    let payload: FlowiseVectorQueryResponse = serde_json::from_value(value.clone())?;
    Ok(payload
        .docs
        .into_iter()
        .take(top_k as usize)
        .enumerate()
        .map(|(rank, doc)| {
            let content = doc.page_content.unwrap_or_default();
            let title = doc
                .metadata
                .as_ref()
                .and_then(metadata_title)
                .unwrap_or_else(|| "document".to_string());
            let chunk_id = chunk_id_from_content(&content);
            let local_document_id = format!("{title}#{chunk_id}");
            let source_uri = doc.metadata.as_ref().and_then(|metadata| {
                metadata
                    .get("source")
                    .or_else(|| metadata.get("url"))
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            });
            let score = doc
                .metadata
                .as_ref()
                .and_then(|metadata| metadata.get("score"))
                .and_then(Value::as_f64)
                .or_else(|| Some(1.0 / (rank as f64 + 1.0)));
            FlowiseHit {
                local_document_id,
                title,
                snippet: content,
                score,
                source_uri,
            }
        })
        .collect())
}

fn metadata_title(metadata: &Value) -> Option<String> {
    metadata
        .get("source")
        .or_else(|| metadata.get("title"))
        .or_else(|| metadata.get("name"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

#[derive(Debug, Deserialize)]
struct FlowiseVectorQueryResponse {
    #[serde(default)]
    docs: Vec<FlowiseDocument>,
}

#[derive(Debug, Deserialize)]
struct FlowiseDocument {
    #[serde(rename = "pageContent")]
    page_content: Option<String>,
    #[serde(default)]
    metadata: Option<Value>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validates_store_ids_and_builds_url_and_body() {
        assert_eq!(
            store_url("https://flowise.example/", "store-1").unwrap_or_default(),
            "https://flowise.example/api/v1/document-store/store/store-1"
        );
        assert_eq!(
            query_vector_url("https://flowise.example/"),
            "https://flowise.example/api/v1/document-store/vectorstore/query"
        );
        let body = query_vector_body("store-1", "hello");
        assert_eq!(body["storeId"], json!("store-1"));
        assert_eq!(body["query"], json!("hello"));
        assert!(store_url("https://flowise.example", "../x").is_err());
        assert!(store_url("https://flowise.example", "a/b").is_err());
    }

    #[test]
    fn chunk_id_is_stable_and_bounded() {
        let id = chunk_id_from_content("policy snippet");
        assert_eq!(id.len(), 16);
        assert_eq!(id, chunk_id_from_content("policy snippet"));
        assert_ne!(id, chunk_id_from_content("other"));
    }

    #[test]
    fn parses_hits_with_top_k_and_score_fallback() -> Result<(), serde_json::Error> {
        let root = json!({"docs": [
            {"pageContent": "policy snippet", "metadata": {"source": "Policy Doc", "url": "file://policy.txt"}},
            {"pageContent": "second", "metadata": {"title": "Second", "score": 0.25, "url": "https://example/second"}}
        ]});
        let hits = parse_vector_query_hits(&root, 1)?;
        assert_eq!(hits.len(), 1);
        let chunk_id = chunk_id_from_content("policy snippet");
        assert_eq!(hits[0].local_document_id, format!("Policy Doc#{chunk_id}"));
        assert_eq!(hits[0].title, "Policy Doc");
        assert_eq!(hits[0].snippet, "policy snippet");
        assert_eq!(hits[0].source_uri.as_deref(), Some("Policy Doc"));
        assert_eq!(hits[0].score, Some(1.0));
        let all = parse_vector_query_hits(&root, 5)?;
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].score, Some(0.25));
        assert_eq!(all[1].source_uri.as_deref(), Some("https://example/second"));
        Ok(())
    }
}

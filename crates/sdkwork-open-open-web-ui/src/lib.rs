//! Open WebUI knowledge retrieval REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// Maximum accepted knowledge id length.
pub const KNOWLEDGE_ID_MAX_LEN: usize = 256;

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

/// One parsed Open WebUI retrieval hit.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenWebuiHit {
    /// Document-local identifier (`title#chunkId`).
    pub local_document_id: String,
    /// Title derived from metadata, falling back to `document`.
    pub title: String,
    /// Chunk content.
    pub snippet: String,
    /// Similarity score (`1.0 - distance`).
    pub score: Option<f64>,
    /// Source URI derived from metadata.
    pub source_uri: Option<String>,
}

fn encode_path_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT_ENCODE_SET).to_string()
}

fn is_valid_knowledge_id(value: &str) -> bool {
    if value.is_empty() || value.len() > KNOWLEDGE_ID_MAX_LEN || value == "." || value == ".." {
        return false;
    }
    value.bytes().all(|byte| {
        matches!(
            byte,
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b':' | b'-'
        )
    })
}

/// Builds the Open WebUI knowledge URL.
///
/// # Errors
///
/// Returns a validation message when the knowledge id is unsafe.
pub fn knowledge_url(base_url: &str, knowledge_id: &str) -> Result<String, String> {
    if !is_valid_knowledge_id(knowledge_id) {
        return Err("Open WebUI knowledge id must match [A-Za-z0-9._:-]{1,256}".to_string());
    }
    Ok(format!(
        "{}/api/v1/knowledge/{}",
        base_url.trim_end_matches('/'),
        encode_path_segment(knowledge_id)
    ))
}

/// Builds the Open WebUI retrieval query URL.
#[must_use]
pub fn retrieval_query_url(base_url: &str) -> String {
    format!(
        "{}/api/v1/retrieval/query/collection",
        base_url.trim_end_matches('/')
    )
}

/// Builds the Open WebUI retrieval query request body.
#[must_use]
pub fn retrieval_query_body(knowledge_id: &str, query: &str, top_k: u32) -> Value {
    json!({
        "collection_names": [knowledge_id],
        "query": query,
        "k": top_k,
        "hybrid": false,
    })
}

/// Computes the 16-hex-character content-derived chunk id.
#[must_use]
pub fn chunk_id_from_content(content: &str) -> String {
    let digest = Sha256::digest(content.as_bytes());
    hex::encode(digest)[..16].to_string()
}

/// Parses Open WebUI retrieval hits and converts distances to similarity scores.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_query_hits(value: &Value) -> Result<Vec<OpenWebuiHit>, serde_json::Error> {
    let payload: OpenWebuiQueryResponse = serde_json::from_value(value.clone())?;
    let documents = payload.documents.into_iter().next().unwrap_or_default();
    let metadatas = payload.metadatas.into_iter().next().unwrap_or_default();
    let distances = payload.distances.into_iter().next().unwrap_or_default();
    Ok(documents
        .into_iter()
        .zip(metadatas)
        .zip(distances)
        .map(|((content, metadata), distance)| {
            let title = metadata
                .get("source")
                .or_else(|| metadata.get("name"))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .unwrap_or("document")
                .to_string();
            let chunk_id = chunk_id_from_content(&content);
            let local_document_id = format!("{title}#{chunk_id}");
            let source_uri = metadata
                .get("url")
                .or_else(|| metadata.get("source"))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_owned);
            OpenWebuiHit {
                local_document_id,
                title,
                snippet: content,
                source_uri,
                score: Some(1.0 - distance),
            }
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct OpenWebuiQueryResponse {
    #[serde(default)]
    distances: Vec<Vec<f64>>,
    #[serde(default)]
    documents: Vec<Vec<String>>,
    #[serde(default)]
    metadatas: Vec<Vec<Value>>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validates_knowledge_ids_and_builds_urls_and_body() {
        assert_eq!(
            knowledge_url("https://openwebui.example/", "kb-1").unwrap_or_default(),
            "https://openwebui.example/api/v1/knowledge/kb-1"
        );
        assert_eq!(
            retrieval_query_url("https://openwebui.example"),
            "https://openwebui.example/api/v1/retrieval/query/collection"
        );
        let body = retrieval_query_body("kb-1", "hello", 5);
        assert_eq!(body["collection_names"][0], json!("kb-1"));
        assert_eq!(body["query"], json!("hello"));
        assert_eq!(body["k"], json!(5));
        assert_eq!(body["hybrid"], json!(false));
        assert!(knowledge_url("https://openwebui.example", "../x").is_err());
    }

    #[test]
    fn chunk_id_is_stable_and_bounded() {
        let id = chunk_id_from_content("policy snippet");
        assert_eq!(id.len(), 16);
        assert_eq!(id, chunk_id_from_content("policy snippet"));
        assert_ne!(id, chunk_id_from_content("other"));
    }

    #[test]
    fn parses_hits_and_converts_distances_to_scores() -> Result<(), serde_json::Error> {
        let root = json!({
            "documents": [["policy snippet"]],
            "metadatas": [[{"source": "Policy Doc", "url": "file://policy.txt"}]],
            "distances": [[0.91]]
        });
        let hits = parse_query_hits(&root)?;
        assert_eq!(hits.len(), 1);
        let chunk_id = chunk_id_from_content("policy snippet");
        assert_eq!(hits[0].local_document_id, format!("Policy Doc#{chunk_id}"));
        assert_eq!(hits[0].title, "Policy Doc");
        assert_eq!(hits[0].snippet, "policy snippet");
        assert_eq!(hits[0].source_uri.as_deref(), Some("file://policy.txt"));
        let score = hits[0].score.unwrap_or_default();
        assert!((score - 0.09).abs() < 1e-9, "score was {score}");
        Ok(())
    }
}

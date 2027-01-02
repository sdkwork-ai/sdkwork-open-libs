//! RAGFlow REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

/// Maximum accepted dataset/document/chunk id length.
pub const RESOURCE_ID_MAX_LEN: usize = 256;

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

/// Parsed RAGFlow response envelope.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RagflowEnvelope {
    /// Vendor status code (`0` means success).
    pub code: i32,
    /// Vendor status message when reported.
    pub message: Option<String>,
    /// Response payload when present.
    pub data: Option<Value>,
}

/// One parsed RAGFlow retrieval hit.
#[derive(Clone, Debug, PartialEq)]
pub struct RagflowHit {
    /// Document-local identifier (`document#chunk` when both are usable).
    pub local_document_id: String,
    /// Document title.
    pub title: String,
    /// Chunk content.
    pub snippet: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
    /// RAGFlow document URI when a document id exists.
    pub source_uri: Option<String>,
}

/// Parsed RAGFlow chunk details.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RagflowChunkDetail {
    /// Document title from document_keyword or document_name.
    pub title: Option<String>,
    /// Chunk content.
    pub content: String,
}

fn encode_path_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT_ENCODE_SET).to_string()
}

fn validated<'a>(kind: &str, value: &'a str) -> Result<&'a str, String> {
    let valid = !value.is_empty()
        && value.len() <= RESOURCE_ID_MAX_LEN
        && value != "."
        && value != ".."
        && value.bytes().all(|byte| {
            matches!(
                byte,
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b':' | b'-'
            )
        });
    if valid {
        Ok(value)
    } else {
        Err(format!(
            "RAGFlow {kind} must match [A-Za-z0-9._:-]{{1,256}}"
        ))
    }
}

/// Builds the RAGFlow dataset health URL.
///
/// # Errors
///
/// Returns a validation message when the dataset id is unsafe.
pub fn dataset_health_url(base_url: &str, dataset_id: &str) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    Ok(format!(
        "{}/api/v1/datasets?id={}",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id)
    ))
}

/// Builds the RAGFlow retrieval URL.
#[must_use]
pub fn retrieval_url(base_url: &str) -> String {
    format!("{}/api/v1/retrieval", base_url.trim_end_matches('/'))
}

/// Builds the RAGFlow chunk detail URL.
///
/// # Errors
///
/// Returns a validation message when any id is unsafe.
pub fn chunk_url(
    base_url: &str,
    dataset_id: &str,
    document_id: &str,
    chunk_id: &str,
) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    let document_id = validated("document id", document_id)?;
    let chunk_id = validated("chunk id", chunk_id)?;
    Ok(format!(
        "{}/api/v1/datasets/{}/documents/{}/chunks/{}",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id),
        encode_path_segment(document_id),
        encode_path_segment(chunk_id)
    ))
}

/// Builds the RAGFlow empty-document creation URL.
///
/// # Errors
///
/// Returns a validation message when the dataset id is unsafe.
pub fn create_document_url(base_url: &str, dataset_id: &str) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    Ok(format!(
        "{}/api/v1/datasets/{}/documents?type=empty",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id)
    ))
}

/// Builds the RAGFlow chunk creation URL.
///
/// # Errors
///
/// Returns a validation message when any id is unsafe.
pub fn create_chunk_url(
    base_url: &str,
    dataset_id: &str,
    document_id: &str,
) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    let document_id = validated("document id", document_id)?;
    Ok(format!(
        "{}/api/v1/datasets/{}/documents/{}/chunks",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id),
        encode_path_segment(document_id)
    ))
}

/// Builds the RAGFlow retrieval request body.
#[must_use]
pub fn retrieval_body(query: &str, dataset_id: &str, top_k: u32) -> Value {
    json!({
        "question": query,
        "dataset_ids": [dataset_id],
        "page_size": top_k,
    })
}

/// Builds the RAGFlow create-document request body.
#[must_use]
pub fn create_document_body(title: &str) -> Value {
    json!({ "name": title })
}

/// Builds the RAGFlow create-chunk request body.
#[must_use]
pub fn create_chunk_body(content: &str) -> Value {
    json!({ "content": content })
}

/// Parses a RAGFlow response envelope.
///
/// # Errors
///
/// Returns a deserialization error for an invalid envelope.
pub fn parse_envelope(value: &Value) -> Result<RagflowEnvelope, serde_json::Error> {
    let payload: RagflowEnvelope = serde_json::from_value(value.clone())?;
    Ok(payload)
}

/// Parses retrieval hits from a RAGFlow `data` payload.
///
/// # Errors
///
/// Returns a deserialization error for an invalid chunks payload.
pub fn parse_retrieval_chunks(data: Option<&Value>) -> Result<Vec<RagflowHit>, serde_json::Error> {
    let Some(data) = data else {
        return Ok(Vec::new());
    };
    let parsed: RagflowRetrievalData = serde_json::from_value(data.clone())?;
    Ok(parsed
        .chunks
        .into_iter()
        .map(|chunk| {
            let chunk_id = chunk.id.clone().unwrap_or_else(|| "unknown".to_string());
            let local_document_id = match chunk.document_id.as_deref() {
                Some(document_id)
                    if !document_id.is_empty()
                        && chunk_id != "unknown"
                        && document_id != chunk_id =>
                {
                    format!("{document_id}#{chunk_id}")
                }
                _ => chunk_id.clone(),
            };
            let title = chunk
                .document_keyword
                .or(chunk.document_name)
                .unwrap_or_else(|| chunk_id.clone());
            RagflowHit {
                local_document_id,
                title,
                snippet: chunk.content.unwrap_or_default(),
                score: chunk.similarity,
                source_uri: chunk
                    .document_id
                    .map(|value| format!("ragflow://document/{value}/chunks/{chunk_id}")),
            }
        })
        .collect())
}

/// Parses chunk details from a RAGFlow `data` payload.
///
/// # Errors
///
/// Returns a deserialization error for an invalid chunk payload.
pub fn parse_chunk_detail(
    data: Option<&Value>,
) -> Result<Option<RagflowChunkDetail>, serde_json::Error> {
    let Some(data) = data else {
        return Ok(None);
    };
    let parsed: RagflowChunkDetailPayload = serde_json::from_value(data.clone())?;
    Ok(Some(RagflowChunkDetail {
        title: parsed.document_keyword.or(parsed.document_name),
        content: parsed.content.unwrap_or_default(),
    }))
}

/// Extracts the remote document id from a RAGFlow create-document `data` payload.
#[must_use]
pub fn parse_remote_document_id(data: Option<&Value>) -> Option<String> {
    data.and_then(|data| {
        data.as_array()
            .and_then(|items| items.first())
            .or(Some(data))
            .and_then(|document| document.get("id"))
    })
    .and_then(Value::as_str)
    .map(str::to_owned)
}

#[derive(Debug, Deserialize)]
struct RagflowRetrievalData {
    #[serde(default)]
    chunks: Vec<RagflowChunk>,
}

#[derive(Debug, Deserialize)]
struct RagflowChunk {
    id: Option<String>,
    content: Option<String>,
    document_id: Option<String>,
    document_keyword: Option<String>,
    document_name: Option<String>,
    similarity: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct RagflowChunkDetailPayload {
    content: Option<String>,
    document_keyword: Option<String>,
    document_name: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validates_ids_and_builds_urls_and_bodies() {
        assert_eq!(
            dataset_health_url("https://ragflow.example/", "ds-1").unwrap_or_default(),
            "https://ragflow.example/api/v1/datasets?id=ds-1"
        );
        assert_eq!(
            retrieval_url("https://ragflow.example"),
            "https://ragflow.example/api/v1/retrieval"
        );
        assert_eq!(
            chunk_url("https://ragflow.example/", "ds-1", "doc-1", "ch-1").unwrap_or_default(),
            "https://ragflow.example/api/v1/datasets/ds-1/documents/doc-1/chunks/ch-1"
        );
        assert_eq!(
            create_document_url("https://ragflow.example", "ds-1").unwrap_or_default(),
            "https://ragflow.example/api/v1/datasets/ds-1/documents?type=empty"
        );
        assert_eq!(
            create_chunk_url("https://ragflow.example", "ds-1", "doc-1").unwrap_or_default(),
            "https://ragflow.example/api/v1/datasets/ds-1/documents/doc-1/chunks"
        );
        assert!(chunk_url("https://ragflow.example", "../x", "doc", "ch").is_err());
        let body = retrieval_body("hello", "ds-1", 5);
        assert_eq!(body["question"], json!("hello"));
        assert_eq!(body["dataset_ids"][0], json!("ds-1"));
        assert_eq!(body["page_size"], json!(5));
        assert_eq!(create_document_body("Doc"), json!({"name": "Doc"}));
        assert_eq!(create_chunk_body("Text"), json!({"content": "Text"}));
    }

    #[test]
    fn parses_envelope_chunks_details_and_remote_ids() -> Result<(), serde_json::Error> {
        let root = json!({
            "code": 0,
            "data": {"chunks": [{
                "id": "chunk-1",
                "content": "ragflow snippet",
                "document_id": "doc-9",
                "document_keyword": "Policy Doc",
                "similarity": 0.87
            }]}
        });
        let envelope = parse_envelope(&root)?;
        assert_eq!(envelope.code, 0);
        let hits = parse_retrieval_chunks(envelope.data.as_ref())?;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].local_document_id, "doc-9#chunk-1");
        assert_eq!(hits[0].title, "Policy Doc");
        assert_eq!(hits[0].snippet, "ragflow snippet");
        assert_eq!(hits[0].score, Some(0.87));
        assert_eq!(
            hits[0].source_uri.as_deref(),
            Some("ragflow://document/doc-9/chunks/chunk-1")
        );
        let detail = parse_chunk_detail(Some(&json!({"content": "C", "document_name": "T"})))?;
        assert_eq!(detail.as_ref().and_then(|d| d.title.as_deref()), Some("T"));
        assert_eq!(detail.as_ref().map(|d| d.content.as_str()), Some("C"));
        assert!(parse_retrieval_chunks(None)?.is_empty());
        assert_eq!(
            parse_remote_document_id(Some(&json!([{"id": "doc-1"}]))).as_deref(),
            Some("doc-1")
        );
        Ok(())
    }
}

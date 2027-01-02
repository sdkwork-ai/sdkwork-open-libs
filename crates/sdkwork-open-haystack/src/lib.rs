//! Haystack Hayhooks and Deepset Cloud REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

/// Maximum accepted workspace/pipeline name length.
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

/// One normalized Haystack document record.
#[derive(Clone, Debug, PartialEq)]
pub struct HaystackDocumentRecord {
    /// Document identifier from the payload, metadata, or content hash.
    pub document_id: String,
    /// Document title from metadata or payload fallbacks.
    pub title: String,
    /// Document chunk content.
    pub content: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
    /// Source URI from metadata when reported.
    pub source_uri: Option<String>,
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
            "Haystack {kind} must match [A-Za-z0-9._:-]{{1,256}}"
        ))
    }
}

/// Builds the Hayhooks status endpoint URL.
#[must_use]
pub fn hayhooks_status_url(base_url: &str) -> String {
    format!("{}/status", base_url.trim_end_matches('/'))
}

/// Builds the Deepset Cloud pipeline endpoint URL.
///
/// # Errors
///
/// Returns a validation message when the workspace or pipeline name is unsafe.
pub fn deepset_cloud_pipeline_url(
    base_url: &str,
    workspace: &str,
    pipeline: &str,
) -> Result<String, String> {
    let workspace = validated("workspace name", workspace)?;
    let pipeline = validated("pipeline name", pipeline)?;
    Ok(format!(
        "{}/api/v1/workspaces/{}/pipelines/{}",
        base_url.trim_end_matches('/'),
        encode_path_segment(workspace),
        encode_path_segment(pipeline)
    ))
}

/// Builds the Hayhooks pipeline run endpoint URL.
///
/// # Errors
///
/// Returns a validation message when the pipeline name is unsafe.
pub fn hayhooks_run_url(base_url: &str, pipeline: &str) -> Result<String, String> {
    let pipeline = validated("pipeline name", pipeline)?;
    Ok(format!(
        "{}/{}/run",
        base_url.trim_end_matches('/'),
        encode_path_segment(pipeline)
    ))
}

/// Builds the Deepset Cloud pipeline search endpoint URL.
///
/// # Errors
///
/// Returns a validation message when the workspace or pipeline name is unsafe.
pub fn deepset_cloud_search_url(
    base_url: &str,
    workspace: &str,
    pipeline: &str,
) -> Result<String, String> {
    let workspace = validated("workspace name", workspace)?;
    let pipeline = validated("pipeline name", pipeline)?;
    Ok(format!(
        "{}/api/v1/workspaces/{}/pipelines/{}/search",
        base_url.trim_end_matches('/'),
        encode_path_segment(workspace),
        encode_path_segment(pipeline)
    ))
}

/// Builds the Hayhooks pipeline run request body.
#[must_use]
pub fn hayhooks_run_body(query_field: &str, query: &str) -> Value {
    let mut body = Map::new();
    body.insert(query_field.to_string(), Value::String(query.to_string()));
    Value::Object(body)
}

/// Builds the Deepset Cloud search request body.
#[must_use]
pub fn deepset_cloud_search_body(query: &str, top_k: u32) -> Value {
    json!({
        "queries": [query],
        "params": {
            "retriever": { "top_k": top_k }
        }
    })
}

/// Extracts Haystack document records from a nested pipeline payload.
#[must_use]
pub fn extract_haystack_documents(value: &Value) -> Vec<HaystackDocumentRecord> {
    let mut documents = Vec::new();
    collect_document_nodes(value, &mut documents);
    documents
}

fn collect_document_nodes(value: &Value, out: &mut Vec<HaystackDocumentRecord>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_document_nodes(item, out);
            }
        }
        Value::Object(map) => {
            if looks_like_document(map) {
                if let Some(record) = parse_document_object(map) {
                    out.push(record);
                    return;
                }
            }

            for key in ["documents", "results", "answers", "retriever", "data"] {
                if let Some(nested) = map.get(key) {
                    collect_document_nodes(nested, out);
                }
            }
        }
        _ => {}
    }
}

fn looks_like_document(map: &Map<String, Value>) -> bool {
    map.contains_key("content")
        || map.contains_key("page_content")
        || map.contains_key("text")
        || map.contains_key("document")
}

fn parse_document_object(map: &Map<String, Value>) -> Option<HaystackDocumentRecord> {
    let content = map
        .get("content")
        .or_else(|| map.get("page_content"))
        .or_else(|| map.get("text"))
        .or_else(|| map.get("document"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())?
        .to_string();

    let meta = map
        .get("meta")
        .or_else(|| map.get("metadata"))
        .cloned()
        .unwrap_or(Value::Null);

    let document_id = map
        .get("id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| meta_string(&meta, "id"))
        .unwrap_or_else(|| chunk_id_from_content(&content));

    let title = meta_string(&meta, "title")
        .or_else(|| meta_string(&meta, "source"))
        .or_else(|| meta_string(&meta, "name"))
        .or_else(|| map.get("title").and_then(Value::as_str).map(str::to_string))
        .unwrap_or_else(|| document_id.clone());

    let score = map
        .get("score")
        .or_else(|| map.get("similarity"))
        .and_then(Value::as_f64);

    let source_uri = meta_string(&meta, "source")
        .or_else(|| meta_string(&meta, "url"))
        .or_else(|| meta_string(&meta, "file_path"));

    Some(HaystackDocumentRecord {
        document_id,
        title,
        content,
        score,
        source_uri,
    })
}

fn meta_string(meta: &Value, key: &str) -> Option<String> {
    meta.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Derives a stable chunk id from content (first 16 hex chars of SHA-256).
#[must_use]
pub fn chunk_id_from_content(content: &str) -> String {
    let digest = Sha256::digest(content.as_bytes());
    hex::encode(digest)[..16].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_endpoint_urls_and_rejects_unsafe_ids() {
        assert_eq!(
            hayhooks_status_url("https://hooks.example/"),
            "https://hooks.example/status"
        );
        assert_eq!(
            deepset_cloud_pipeline_url("https://cloud.deepset.ai/", "ws_1", "pipe-1"),
            Ok("https://cloud.deepset.ai/api/v1/workspaces/ws_1/pipelines/pipe-1".to_string())
        );
        assert_eq!(
            hayhooks_run_url("https://hooks.example", "pipe-1"),
            Ok("https://hooks.example/pipe-1/run".to_string())
        );
        assert_eq!(
            deepset_cloud_search_url("https://cloud.deepset.ai", "ws_1", "pipe-1"),
            Ok(
                "https://cloud.deepset.ai/api/v1/workspaces/ws_1/pipelines/pipe-1/search"
                    .to_string()
            )
        );
        assert!(deepset_cloud_pipeline_url("https://cloud.deepset.ai", "../ws", "pipe").is_err());
        assert!(deepset_cloud_pipeline_url("https://cloud.deepset.ai", "ws", "a/b").is_err());
        assert!(hayhooks_run_url("https://hooks.example", "..").is_err());
        assert!(deepset_cloud_search_url("https://cloud.deepset.ai", "", "pipe").is_err());
    }

    #[test]
    fn builds_request_bodies() {
        let body = hayhooks_run_body("question", "hello");
        assert_eq!(body["question"], json!("hello"));
        let body = deepset_cloud_search_body("hello", 7);
        assert_eq!(body["queries"], json!(["hello"]));
        assert_eq!(body["params"]["retriever"]["top_k"], json!(7));
    }

    #[test]
    fn chunk_id_is_stable_and_bounded() {
        let id = chunk_id_from_content("policy snippet");
        assert_eq!(id.len(), 16);
        assert_eq!(id, chunk_id_from_content("policy snippet"));
        assert_ne!(id, chunk_id_from_content("other"));
    }

    #[test]
    fn extracts_documents_from_hayhooks_wrapper_payload() {
        let payload = json!({
            "retriever": {
                "documents": [{
                    "id": "doc-1",
                    "content": "policy snippet",
                    "meta": {
                        "title": "Policy Doc",
                        "source": "file://policy.txt"
                    },
                    "score": 0.91
                }]
            }
        });
        let documents = extract_haystack_documents(&payload);

        assert_eq!(documents.len(), 1);
        assert_eq!(documents[0].document_id, "doc-1");
        assert_eq!(documents[0].title, "Policy Doc");
        assert_eq!(documents[0].content, "policy snippet");
        assert_eq!(documents[0].score, Some(0.91));
        assert_eq!(
            documents[0].source_uri.as_deref(),
            Some("file://policy.txt")
        );
    }

    #[test]
    fn extracts_documents_from_deepset_search_payload() {
        let payload = json!({
            "results": [{
                "documents": [{
                    "content": "cloud snippet",
                    "meta": { "title": "Cloud Doc" },
                    "id": "cloud-1"
                }]
            }]
        });
        let documents = extract_haystack_documents(&payload);

        assert_eq!(documents.len(), 1);
        assert_eq!(documents[0].title, "Cloud Doc");
    }

    #[test]
    fn derives_chunk_ids_and_metadata_fallbacks() {
        let payload = json!({
            "results": [{
                "documents": [{
                    "page_content": "fallback snippet",
                    "metadata": {
                        "source": "Policy Doc",
                        "url": "https://example/doc"
                    }
                }]
            }]
        });
        let documents = extract_haystack_documents(&payload);

        assert_eq!(documents.len(), 1);
        assert_eq!(
            documents[0].document_id,
            chunk_id_from_content("fallback snippet")
        );
        assert_eq!(documents[0].title, "Policy Doc");
        assert!(documents[0].score.is_none());
        assert_eq!(documents[0].source_uri.as_deref(), Some("Policy Doc"));
    }
}

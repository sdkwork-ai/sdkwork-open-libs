//! Dify dataset REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

/// Maximum accepted path-segment id length.
pub const PATH_SEGMENT_MAX_LEN: usize = 256;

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

/// One parsed Dify retrieval hit.
#[derive(Clone, Debug, PartialEq)]
pub struct DifyHit {
    /// Document-local identifier combining the parent document and segment when possible.
    pub local_document_id: String,
    /// Document title when reported, falling back to the segment id.
    pub title: String,
    /// Segment content.
    pub snippet: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
    /// Dify document URI when a parent document id exists.
    pub source_uri: Option<String>,
}

/// Parsed Dify segment details.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DifySegmentDetail {
    /// Parent document title when reported.
    pub title: Option<String>,
    /// Segment content.
    pub content: String,
}

fn encode_path_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT_ENCODE_SET).to_string()
}

fn is_valid_path_segment(value: &str) -> bool {
    if value.is_empty() || value.len() > PATH_SEGMENT_MAX_LEN || value == "." || value == ".." {
        return false;
    }
    value.bytes().all(|byte| {
        matches!(
            byte,
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b':' | b'-'
        )
    })
}

fn validated<'a>(kind: &str, value: &'a str) -> Result<&'a str, String> {
    if is_valid_path_segment(value) {
        Ok(value)
    } else {
        Err(format!("Dify {kind} must match [A-Za-z0-9._:-]{{1,256}}"))
    }
}

/// Builds the Dify dataset URL.
///
/// # Errors
///
/// Returns a validation message when the dataset id is unsafe.
pub fn dataset_url(base_url: &str, dataset_id: &str) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    Ok(format!(
        "{}/datasets/{}",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id)
    ))
}

/// Builds the Dify dataset retrieve URL.
///
/// # Errors
///
/// Returns a validation message when the dataset id is unsafe.
pub fn retrieve_url(base_url: &str, dataset_id: &str) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    Ok(format!(
        "{}/datasets/{}/retrieve",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id)
    ))
}

/// Builds the Dify segment detail URL.
///
/// # Errors
///
/// Returns a validation message when an id is unsafe.
pub fn segment_url(
    base_url: &str,
    dataset_id: &str,
    document_id: &str,
    segment_id: &str,
) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    let document_id = validated("document id", document_id)?;
    let segment_id = validated("segment id", segment_id)?;
    Ok(format!(
        "{}/datasets/{}/documents/{}/segments/{}",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id),
        encode_path_segment(document_id),
        encode_path_segment(segment_id)
    ))
}

/// Builds the Dify create-by-text URL.
///
/// # Errors
///
/// Returns a validation message when the dataset id is unsafe.
pub fn create_document_url(base_url: &str, dataset_id: &str) -> Result<String, String> {
    let dataset_id = validated("dataset id", dataset_id)?;
    Ok(format!(
        "{}/datasets/{}/document/create-by-text",
        base_url.trim_end_matches('/'),
        encode_path_segment(dataset_id)
    ))
}

/// Builds the Dify retrieve request body.
#[must_use]
pub fn retrieve_body(query: &str, top_k: u32) -> Value {
    json!({
        "query": query,
        "top_k": top_k,
    })
}

/// Builds the Dify create-by-text request body.
#[must_use]
pub fn create_document_body(title: &str, content: &str) -> Value {
    json!({
        "name": title,
        "text": content,
        "indexing_technique": "high_quality",
        "process_rule": { "mode": "automatic" },
    })
}

/// Parses Dify retrieve hits.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_retrieve_hits(value: &Value) -> Result<Vec<DifyHit>, serde_json::Error> {
    let parsed: DifyRetrieveResponse = serde_json::from_value(value.clone())?;
    Ok(parsed
        .records
        .into_iter()
        .map(|record| {
            let segment = record.segment;
            let segment_id = segment
                .id
                .clone()
                .or_else(|| segment.document_id.clone())
                .unwrap_or_else(|| "unknown".to_string());
            let parent_document_id = segment.document_id.clone();
            let local_document_id = match parent_document_id.as_deref() {
                Some(document_id)
                    if !document_id.is_empty()
                        && segment_id != "unknown"
                        && document_id != segment_id =>
                {
                    format!("{document_id}#{segment_id}")
                }
                _ => segment_id.clone(),
            };
            let title = segment
                .document
                .and_then(|document| document.name)
                .unwrap_or_else(|| segment_id.clone());
            DifyHit {
                local_document_id,
                title,
                snippet: segment.content.unwrap_or_default(),
                score: record.score,
                source_uri: parent_document_id.map(|document_id| {
                    format!("dify://documents/{document_id}/segments/{segment_id}")
                }),
            }
        })
        .collect())
}

/// Parses Dify segment details.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_segment(value: &Value) -> Result<Option<DifySegmentDetail>, serde_json::Error> {
    let payload: DifySegmentDetailResponse = serde_json::from_value(value.clone())?;
    Ok(payload.data.map(|segment| DifySegmentDetail {
        title: segment.document.and_then(|document| document.name),
        content: segment.content.unwrap_or_default(),
    }))
}

/// Extracts the remote document id from a Dify create-by-text response.
#[must_use]
pub fn parse_sync_document_id(value: &Value) -> Option<String> {
    value
        .get("data")
        .and_then(|data| {
            data.get("document")
                .and_then(|document| document.get("id"))
                .or_else(|| data.get("id"))
                .or_else(|| data.get("document_id"))
        })
        .and_then(Value::as_str)
        .map(str::to_owned)
}

#[derive(Debug, Deserialize)]
struct DifyRetrieveResponse {
    #[serde(default)]
    records: Vec<DifyRetrieveRecord>,
}

#[derive(Debug, Deserialize)]
struct DifyRetrieveRecord {
    segment: DifySegment,
    score: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct DifySegment {
    id: Option<String>,
    #[serde(rename = "document_id")]
    document_id: Option<String>,
    content: Option<String>,
    document: Option<DifySegmentDocument>,
}

#[derive(Debug, Deserialize)]
struct DifySegmentDocument {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DifySegmentDetailResponse {
    data: Option<DifySegmentDetailPayload>,
}

#[derive(Debug, Deserialize)]
struct DifySegmentDetailPayload {
    content: Option<String>,
    document: Option<DifySegmentDocument>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validates_ids_and_builds_urls() {
        assert_eq!(
            dataset_url("https://dify.example/", "ds-1").unwrap_or_default(),
            "https://dify.example/datasets/ds-1"
        );
        assert_eq!(
            retrieve_url("https://dify.example", "ds-1").unwrap_or_default(),
            "https://dify.example/datasets/ds-1/retrieve"
        );
        assert_eq!(
            segment_url("https://dify.example/", "ds-1", "doc-1", "seg-1").unwrap_or_default(),
            "https://dify.example/datasets/ds-1/documents/doc-1/segments/seg-1"
        );
        assert_eq!(
            create_document_url("https://dify.example", "ds-1").unwrap_or_default(),
            "https://dify.example/datasets/ds-1/document/create-by-text"
        );
        assert!(dataset_url("https://dify.example", "../x").is_err());
        assert!(segment_url("https://dify.example", "ds-1", "a/b", "seg-1").is_err());
    }

    #[test]
    fn builds_retrieve_and_create_bodies() {
        assert_eq!(
            retrieve_body("hello", 4),
            json!({"query": "hello", "top_k": 4})
        );
        let body = create_document_body("Title", "Body");
        assert_eq!(body["name"], json!("Title"));
        assert_eq!(body["text"], json!("Body"));
        assert_eq!(body["indexing_technique"], json!("high_quality"));
        assert_eq!(body["process_rule"]["mode"], json!("automatic"));
    }

    #[test]
    fn parses_hits_segments_and_sync_ids() -> Result<(), serde_json::Error> {
        let root = json!({
            "records": [{
                "segment": {
                    "id": "seg-1",
                    "document_id": "doc-1",
                    "content": "hello world",
                    "document": {"name": "Doc A"}
                },
                "score": 0.91
            }]
        });
        let hits = parse_retrieve_hits(&root)?;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].local_document_id, "doc-1#seg-1");
        assert_eq!(hits[0].title, "Doc A");
        assert_eq!(hits[0].snippet, "hello world");
        assert_eq!(hits[0].score, Some(0.91));
        assert_eq!(
            hits[0].source_uri.as_deref(),
            Some("dify://documents/doc-1/segments/seg-1")
        );
        let segment = parse_segment(&json!({"data": {"content": "C", "document": {"name": "T"}}}))?;
        assert_eq!(segment.as_ref().and_then(|s| s.title.as_deref()), Some("T"));
        assert_eq!(segment.as_ref().map(|s| s.content.as_str()), Some("C"));
        assert_eq!(
            parse_sync_document_id(&json!({"data": {"document": {"id": "doc-9"}}})).as_deref(),
            Some("doc-9")
        );
        Ok(())
    }
}

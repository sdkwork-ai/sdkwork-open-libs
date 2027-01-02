//! Qdrant REST API endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

/// Maximum accepted collection name length.
pub const COLLECTION_NAME_MAX_LEN: usize = 256;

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

/// One parsed Qdrant search hit.
#[derive(Clone, Debug, PartialEq)]
pub struct QdrantHit {
    /// Provider point identifier.
    pub point_id: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
    /// Title derived from the payload, falling back to the point id.
    pub title: String,
    /// Snippet text derived from the payload.
    pub content: String,
    /// Source URI derived from the payload.
    pub source: Option<String>,
}

/// One parsed Qdrant point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QdrantPoint {
    /// Provider point identifier.
    pub point_id: String,
    /// Title derived from the payload when reported.
    pub title: Option<String>,
    /// Content derived from the payload.
    pub content: String,
    /// Source URI derived from the payload.
    pub source: Option<String>,
}

/// Collection metadata returned by Qdrant.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct QdrantCollectionInfo {
    /// Number of points in the collection.
    #[serde(default)]
    pub points_count: Option<u64>,
}

/// Validates a collection name for safe path interpolation.
#[must_use]
pub fn is_valid_collection_name(value: &str) -> bool {
    if value.is_empty() || value.len() > COLLECTION_NAME_MAX_LEN || value == "." || value == ".." {
        return false;
    }
    value.bytes().all(|byte| {
        matches!(
            byte,
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b':' | b'-'
        )
    })
}

fn encoded_path_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT_ENCODE_SET).to_string()
}

/// Builds one Qdrant collection URL after validating the collection name.
///
/// # Errors
///
/// Returns a validation message when the collection name is unsafe.
pub fn collection_url(
    base_url: &str,
    collection_name: &str,
    suffix: &str,
) -> Result<String, String> {
    if !is_valid_collection_name(collection_name) {
        return Err("Qdrant collection name must match [A-Za-z0-9._:-]{1,256}".to_string());
    }
    Ok(format!(
        "{}/collections/{}{suffix}",
        base_url.trim_end_matches('/'),
        encoded_path_segment(collection_name)
    ))
}

/// Builds the collection health URL.
///
/// # Errors
///
/// Returns a validation message when the collection name is unsafe.
pub fn health_url(base_url: &str, collection_name: &str) -> Result<String, String> {
    collection_url(base_url, collection_name, "")
}

/// Builds the point query URL.
///
/// # Errors
///
/// Returns a validation message when the collection name is unsafe.
pub fn query_points_url(base_url: &str, collection_name: &str) -> Result<String, String> {
    collection_url(base_url, collection_name, "/points/query")
}

/// Builds the point lookup URL.
///
/// # Errors
///
/// Returns a validation message when the collection name is unsafe.
pub fn get_points_url(base_url: &str, collection_name: &str) -> Result<String, String> {
    collection_url(base_url, collection_name, "/points")
}

/// Builds the Qdrant query request body.
#[must_use]
pub fn search_body(
    query: &str,
    query_model: &str,
    top_k: u32,
    using_vector: Option<&str>,
) -> Value {
    let mut body = json!({
        "query": {
            "text": query,
            "model": query_model,
        },
        "limit": top_k,
        "with_payload": true,
    });
    if let Some(using_vector) = using_vector {
        body["using"] = Value::String(using_vector.to_string());
    }
    body
}

/// Builds the point lookup request body.
#[must_use]
pub fn get_points_body(point_id: &str) -> Value {
    json!({
        "ids": [parse_point_id(point_id)],
        "with_payload": true,
    })
}

/// Converts a string point id into Qdrant's numeric-or-string id shape.
#[must_use]
pub fn parse_point_id(point_id: &str) -> Value {
    if let Ok(value) = point_id.parse::<u64>() {
        Value::Number(value.into())
    } else {
        Value::String(point_id.to_string())
    }
}

/// Parses search hits from a Qdrant query response.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_search_hits(value: &Value) -> Result<Vec<QdrantHit>, serde_json::Error> {
    let response: QdrantQueryResponse = serde_json::from_value(value.clone())?;
    let points = response
        .result
        .map(|result| result.points)
        .unwrap_or_default();
    Ok(points
        .into_iter()
        .map(|point| {
            let payload = point.payload.unwrap_or(Value::Null);
            let point_id = point_id_string(&point.id);
            let title = payload_title(&payload).unwrap_or_else(|| point_id.clone());
            QdrantHit {
                point_id,
                score: point.score,
                title,
                content: payload_content(&payload),
                source: payload_source(&payload),
            }
        })
        .collect())
}

/// Parses the first point from a Qdrant point lookup response.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_point(value: &Value) -> Result<Option<QdrantPoint>, serde_json::Error> {
    let response: QdrantGetPointsResponse = serde_json::from_value(value.clone())?;
    Ok(response.result.into_iter().next().map(|point| {
        let payload = point.payload.unwrap_or(Value::Null);
        QdrantPoint {
            point_id: point_id_string(&point.id),
            title: payload_title(&payload),
            content: payload_content(&payload),
            source: payload_source(&payload),
        }
    }))
}

/// Parses collection metadata from a Qdrant collection response.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_collection_info(
    value: &Value,
) -> Result<Option<QdrantCollectionInfo>, serde_json::Error> {
    let response: QdrantCollectionResponse = serde_json::from_value(value.clone())?;
    Ok(response.result)
}

fn payload_title(payload: &Value) -> Option<String> {
    payload
        .get("title")
        .or_else(|| payload.get("source"))
        .or_else(|| payload.get("name"))
        .or_else(|| payload.get("document"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn payload_content(payload: &Value) -> String {
    payload
        .get("text")
        .or_else(|| payload.get("content"))
        .or_else(|| payload.get("page_content"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn payload_source(payload: &Value) -> Option<String> {
    payload
        .get("source")
        .or_else(|| payload.get("url"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn point_id_string(id: &Value) -> String {
    match id {
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        other => other.to_string(),
    }
}

#[derive(Debug, Deserialize)]
struct QdrantQueryResponse {
    result: Option<QdrantQueryResult>,
}

#[derive(Debug, Deserialize)]
struct QdrantQueryResult {
    #[serde(default)]
    points: Vec<QdrantScoredPoint>,
}

#[derive(Debug, Deserialize)]
struct QdrantScoredPoint {
    id: Value,
    score: Option<f64>,
    payload: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct QdrantGetPointsResponse {
    #[serde(default)]
    result: Vec<QdrantPointRecord>,
}

#[derive(Debug, Deserialize)]
struct QdrantPointRecord {
    id: Value,
    payload: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct QdrantCollectionResponse {
    result: Option<QdrantCollectionInfo>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validates_collection_names_and_builds_urls() {
        assert!(is_valid_collection_name("docs_qdrant.v1:prod"));
        assert!(!is_valid_collection_name(""));
        assert!(!is_valid_collection_name("."));
        assert!(!is_valid_collection_name(".."));
        assert!(!is_valid_collection_name("a/b"));
        assert!(!is_valid_collection_name(
            &"a".repeat(COLLECTION_NAME_MAX_LEN + 1)
        ));
        assert_eq!(
            health_url("https://qdrant.example/", "docs-v1").unwrap_or_default(),
            "https://qdrant.example/collections/docs-v1"
        );
        assert_eq!(
            query_points_url("https://qdrant.example", "docs-v1").unwrap_or_default(),
            "https://qdrant.example/collections/docs-v1/points/query"
        );
        assert_eq!(
            get_points_url("https://qdrant.example/", "docs-v1").unwrap_or_default(),
            "https://qdrant.example/collections/docs-v1/points"
        );
        assert!(query_points_url("https://qdrant.example", "../admin").is_err());
    }

    #[test]
    fn builds_search_and_point_bodies() {
        let body = search_body("policy", "text-embedding", 5, Some("dense"));
        assert_eq!(body["query"]["text"], json!("policy"));
        assert_eq!(body["query"]["model"], json!("text-embedding"));
        assert_eq!(body["limit"], json!(5));
        assert_eq!(body["using"], json!("dense"));
        assert!(
            search_body("policy", "text-embedding", 5, None)
                .get("using")
                .is_none()
        );
        assert_eq!(parse_point_id("42"), json!(42));
        assert_eq!(parse_point_id("pt-1"), json!("pt-1"));
        let lookup = get_points_body("pt-1");
        assert_eq!(lookup["ids"][0], json!("pt-1"));
    }

    #[test]
    fn parses_search_hits_and_points() -> Result<(), serde_json::Error> {
        let root = json!({
            "result": {"points": [
                {"id": "pt-1", "score": 0.91, "payload": {"title": "Policy Doc", "text": "policy snippet", "source": "file://policy.txt"}},
                {"id": 7, "score": 0.5, "payload": {"name": "N", "content": "C", "url": "https://example/doc"}}
            ]}
        });
        let hits = parse_search_hits(&root)?;
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].point_id, "pt-1");
        assert_eq!(hits[0].title, "Policy Doc");
        assert_eq!(hits[0].content, "policy snippet");
        assert_eq!(hits[0].source.as_deref(), Some("file://policy.txt"));
        assert_eq!(hits[1].point_id, "7");
        assert_eq!(hits[1].source.as_deref(), Some("https://example/doc"));
        let point =
            parse_point(&json!({"result": [{"id": 7, "payload": {"title": "T", "text": "C"}}]}))?;
        assert_eq!(
            point.as_ref().map(|value| value.point_id.as_str()),
            Some("7")
        );
        assert_eq!(
            point.as_ref().and_then(|value| value.title.as_deref()),
            Some("T")
        );
        assert_eq!(
            parse_collection_info(&json!({"result": {"points_count": 12}}))?
                .and_then(|info| info.points_count),
            Some(12)
        );
        assert!(parse_point(&json!({"result": []}))?.is_none());
        Ok(())
    }
}

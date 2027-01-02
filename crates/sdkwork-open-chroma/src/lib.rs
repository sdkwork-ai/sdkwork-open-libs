//! Chroma v2 REST endpoint, request, and response helpers.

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

/// One parsed Chroma search hit.
#[derive(Clone, Debug, PartialEq)]
pub struct ChromaHit {
    /// Provider record identifier.
    pub record_id: String,
    /// Title derived from metadata, falling back to the record id.
    pub title: String,
    /// Document content.
    pub content: String,
    /// Source URI derived from metadata source/url.
    pub source: Option<String>,
    /// Similarity score derived from the distance.
    pub score: Option<f64>,
}

/// One parsed Chroma record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChromaRecord {
    /// Provider record identifier.
    pub record_id: String,
    /// Title derived from metadata when reported.
    pub title: Option<String>,
    /// Document content.
    pub content: String,
    /// Source URI derived from metadata source/url.
    pub source: Option<String>,
}

/// Collection metadata returned by Chroma.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ChromaCollection {
    /// Collection identifier.
    pub id: String,
    /// Collection name when reported.
    #[serde(default)]
    pub name: Option<String>,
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

/// Builds one Chroma collection URL after validating tenant, database, and collection id.
///
/// # Errors
///
/// Returns a validation message when any path segment is unsafe.
pub fn collection_url(
    base_url: &str,
    tenant: &str,
    database: &str,
    collection_id: &str,
    suffix: &str,
) -> Result<String, String> {
    for (kind, value) in [
        ("tenant", tenant),
        ("database", database),
        ("collection id", collection_id),
    ] {
        if !is_valid_path_segment(value) {
            return Err(format!("Chroma {kind} must match [A-Za-z0-9._:-]{{1,256}}"));
        }
    }
    Ok(format!(
        "{}/api/v2/tenants/{}/databases/{}/collections/{}{suffix}",
        base_url.trim_end_matches('/'),
        encode_path_segment(tenant),
        encode_path_segment(database),
        encode_path_segment(collection_id)
    ))
}

/// Builds the Chroma heartbeat URL.
#[must_use]
pub fn health_url(base_url: &str) -> String {
    format!("{}/api/v2/heartbeat", base_url.trim_end_matches('/'))
}

/// Builds the Chroma query URL.
///
/// # Errors
///
/// Returns a validation message when any path segment is unsafe.
pub fn query_url(
    base_url: &str,
    tenant: &str,
    database: &str,
    collection_id: &str,
) -> Result<String, String> {
    collection_url(base_url, tenant, database, collection_id, "/query")
}

/// Builds the Chroma get URL.
///
/// # Errors
///
/// Returns a validation message when any path segment is unsafe.
pub fn get_url(
    base_url: &str,
    tenant: &str,
    database: &str,
    collection_id: &str,
) -> Result<String, String> {
    collection_url(base_url, tenant, database, collection_id, "/get")
}

/// Builds the Chroma query request body.
#[must_use]
pub fn query_body(query: &str, top_k: u32) -> Value {
    json!({
        "query_texts": [query],
        "n_results": top_k,
        "include": ["metadatas", "documents", "distances"],
    })
}

/// Builds the Chroma get request body.
#[must_use]
pub fn get_body(record_id: &str) -> Value {
    json!({
        "ids": [record_id],
        "include": ["metadatas", "documents"],
    })
}

/// Parses Chroma query hits.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_query_hits(value: &Value) -> Result<Vec<ChromaHit>, serde_json::Error> {
    let payload: ChromaQueryResponse = serde_json::from_value(value.clone())?;
    let ids = payload.ids.into_iter().next().unwrap_or_default();
    let documents = payload
        .documents
        .unwrap_or_default()
        .into_iter()
        .next()
        .unwrap_or_default();
    let metadatas = payload
        .metadatas
        .unwrap_or_default()
        .into_iter()
        .next()
        .unwrap_or_default();
    let distances = payload
        .distances
        .unwrap_or_default()
        .into_iter()
        .next()
        .unwrap_or_default();
    Ok(ids
        .into_iter()
        .zip(documents)
        .zip(metadatas)
        .zip(distances)
        .map(|(((record_id, content), metadata), distance)| {
            let title = metadata_title(&metadata).unwrap_or_else(|| record_id.clone());
            ChromaHit {
                record_id,
                title,
                content,
                source: metadata_source(&metadata),
                score: Some(1.0 - distance),
            }
        })
        .collect())
}

/// Parses the first Chroma record from a get response.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_get_record(value: &Value) -> Result<Option<ChromaRecord>, serde_json::Error> {
    let payload: ChromaGetResponse = serde_json::from_value(value.clone())?;
    let Some(record_id) = payload.ids.into_iter().next() else {
        return Ok(None);
    };
    let content = payload
        .documents
        .and_then(|documents| documents.into_iter().next())
        .unwrap_or_default();
    let metadata = payload
        .metadatas
        .and_then(|metadatas| metadatas.into_iter().next())
        .unwrap_or(Value::Null);
    Ok(Some(ChromaRecord {
        record_id,
        title: metadata_title(&metadata),
        content,
        source: metadata_source(&metadata),
    }))
}

/// Parses Chroma collection metadata.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_collection(value: &Value) -> Result<ChromaCollection, serde_json::Error> {
    serde_json::from_value(value.clone())
}

fn metadata_title(metadata: &Value) -> Option<String> {
    metadata
        .get("title")
        .or_else(|| metadata.get("source"))
        .or_else(|| metadata.get("name"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn metadata_source(metadata: &Value) -> Option<String> {
    metadata
        .get("source")
        .or_else(|| metadata.get("url"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

#[derive(Debug, Deserialize)]
struct ChromaQueryResponse {
    #[serde(default)]
    ids: Vec<Vec<String>>,
    documents: Option<Vec<Vec<String>>>,
    metadatas: Option<Vec<Vec<Value>>>,
    distances: Option<Vec<Vec<f64>>>,
}

#[derive(Debug, Deserialize)]
struct ChromaGetResponse {
    #[serde(default)]
    ids: Vec<String>,
    documents: Option<Vec<String>>,
    metadatas: Option<Vec<Value>>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn builds_urls_after_validating_path_segments() {
        assert_eq!(
            health_url("https://chroma.example/"),
            "https://chroma.example/api/v2/heartbeat"
        );
        assert_eq!(
            query_url("https://chroma.example/", "tenant-1", "db-1", "coll-1").unwrap_or_default(),
            "https://chroma.example/api/v2/tenants/tenant-1/databases/db-1/collections/coll-1/query"
        );
        assert_eq!(
            get_url("https://chroma.example", "tenant-1", "db-1", "coll-1").unwrap_or_default(),
            "https://chroma.example/api/v2/tenants/tenant-1/databases/db-1/collections/coll-1/get"
        );
        assert!(query_url("https://chroma.example", "../x", "db", "coll").is_err());
        assert!(query_url("https://chroma.example", "tenant", "..", "coll").is_err());
        assert!(query_url("https://chroma.example", "tenant", "db", "a/b").is_err());
    }

    #[test]
    fn builds_query_and_get_bodies() {
        let query = query_body("policy", 5);
        assert_eq!(query["query_texts"][0], json!("policy"));
        assert_eq!(query["n_results"], json!(5));
        assert_eq!(
            query["include"],
            json!(["metadatas", "documents", "distances"])
        );
        let get = get_body("rec-1");
        assert_eq!(get["ids"][0], json!("rec-1"));
    }

    #[test]
    fn parses_hits_records_and_collection() -> Result<(), serde_json::Error> {
        let root = json!({
            "ids": [["rec-1"]],
            "documents": [["policy snippet"]],
            "metadatas": [[{"title": "Policy Doc", "source": "file://policy.txt"}]],
            "distances": [[0.12]]
        });
        let hits = parse_query_hits(&root)?;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].record_id, "rec-1");
        assert_eq!(hits[0].title, "Policy Doc");
        assert_eq!(hits[0].score, Some(0.88));
        assert_eq!(hits[0].source.as_deref(), Some("file://policy.txt"));
        let record = parse_get_record(&json!({
            "ids": ["rec-1"],
            "documents": ["content"],
            "metadatas": [{"title": "Doc", "url": "https://example/doc"}]
        }))?;
        assert_eq!(
            record.as_ref().map(|value| value.record_id.as_str()),
            Some("rec-1")
        );
        assert_eq!(
            record.as_ref().and_then(|value| value.title.as_deref()),
            Some("Doc")
        );
        assert_eq!(
            record.as_ref().and_then(|value| value.source.as_deref()),
            Some("https://example/doc")
        );
        assert!(parse_get_record(&json!({"ids": []}))?.is_none());
        let collection = parse_collection(&json!({"id": "coll-1", "name": "docs"}))?;
        assert_eq!(collection.id, "coll-1");
        assert_eq!(collection.name.as_deref(), Some("docs"));
        Ok(())
    }
}

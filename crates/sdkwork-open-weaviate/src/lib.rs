//! Weaviate GraphQL and REST endpoint, request, and response helpers.

#![warn(missing_docs)]

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

/// Maximum accepted GraphQL identifier length.
pub const GRAPHQL_IDENTIFIER_MAX_LEN: usize = 64;
/// Maximum accepted object id length.
pub const OBJECT_ID_MAX_LEN: usize = 256;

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

/// One parsed Weaviate search hit.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaviateHit {
    /// Provider object identifier.
    pub object_id: String,
    /// Title derived from the configured property, falling back to the object id.
    pub title: String,
    /// Content derived from the configured property.
    pub content: String,
    /// Certainty score when reported.
    pub score: Option<f64>,
    /// Source URI derived from the source/url properties.
    pub source: Option<String>,
}

/// One parsed Weaviate object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeaviateObject {
    /// Title derived from the configured property when reported.
    pub title: Option<String>,
    /// Content derived from the configured property.
    pub content: String,
    /// Source URI derived from the source/url properties.
    pub source: Option<String>,
}

/// Parsed GraphQL search response.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeaviateSearchResponse {
    /// GraphQL error messages, converted to safe diagnostic strings.
    pub errors: Vec<String>,
    /// Parsed search hits.
    pub hits: Vec<WeaviateHit>,
}

/// Validates a Weaviate GraphQL identifier (`^[A-Za-z0-9_]{1,64}$`).
///
/// # Errors
///
/// Returns a validation message when the identifier is unsafe.
pub fn validate_graphql_identifier(kind: &str, value: &str) -> Result<(), String> {
    let valid = !value.is_empty()
        && value.len() <= GRAPHQL_IDENTIFIER_MAX_LEN
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    if valid {
        Ok(())
    } else {
        Err(format!("{kind} must match [A-Za-z0-9_]{{1,64}}"))
    }
}

/// Validates a Weaviate object id for safe path interpolation.
#[must_use]
pub fn is_valid_object_id(value: &str) -> bool {
    if value.is_empty() || value.len() > OBJECT_ID_MAX_LEN || value == "." || value == ".." {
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

/// Builds the Weaviate readiness URL.
#[must_use]
pub fn ready_url(base_url: &str) -> String {
    format!("{}/v1/.well-known/ready", base_url.trim_end_matches('/'))
}

/// Builds the Weaviate GraphQL URL.
#[must_use]
pub fn graphql_url(base_url: &str) -> String {
    format!("{}/v1/graphql", base_url.trim_end_matches('/'))
}

/// Builds one Weaviate object URL after validating both ids.
///
/// # Errors
///
/// Returns a validation message when the class name or object id is unsafe.
pub fn object_url(base_url: &str, class_name: &str, object_id: &str) -> Result<String, String> {
    validate_graphql_identifier("Weaviate class name", class_name)?;
    if !is_valid_object_id(object_id) {
        return Err("Weaviate object id must match [A-Za-z0-9._:-]{1,256}".to_string());
    }
    Ok(format!(
        "{}/v1/objects/{}/{}",
        base_url.trim_end_matches('/'),
        encoded_path_segment(class_name),
        encoded_path_segment(object_id)
    ))
}

/// Builds a parameterized Weaviate nearText GraphQL request body.
///
/// # Errors
///
/// Returns a validation message when a GraphQL identifier is unsafe.
pub fn near_text_body(
    class_name: &str,
    title_property: &str,
    content_property: &str,
    query: &str,
    top_k: u32,
) -> Result<Value, String> {
    validate_graphql_identifier("Weaviate class name", class_name)?;
    validate_graphql_identifier("Weaviate title property", title_property)?;
    validate_graphql_identifier("Weaviate content property", content_property)?;
    let graphql = format!(
        "query NearTextSearch($concepts: [String!]!, $limit: Int!) {{ Get {{ {class_name}(nearText: {{ concepts: $concepts }}, limit: $limit) {{ {title_property} {content_property} _additional {{ id certainty }} }} }} }}"
    );
    Ok(json!({
        "query": graphql,
        "variables": {
            "concepts": [query],
            "limit": top_k,
        },
    }))
}

/// Parses a Weaviate GraphQL search response.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_search_response(
    value: &Value,
    class_name: &str,
    title_property: &str,
    content_property: &str,
) -> Result<WeaviateSearchResponse, serde_json::Error> {
    let response: WeaviateGraphqlResponse = serde_json::from_value(value.clone())?;
    let errors = response
        .errors
        .unwrap_or_default()
        .into_iter()
        .filter_map(|error| error.message)
        .collect::<Vec<_>>();
    let objects = response
        .data
        .and_then(|data| data.get)
        .and_then(|get| get.get(class_name).cloned())
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default();
    let hits = objects
        .into_iter()
        .filter_map(|object| map_object_to_hit(object, title_property, content_property))
        .collect();
    Ok(WeaviateSearchResponse { errors, hits })
}

/// Parses one Weaviate object response.
///
/// # Errors
///
/// Returns a deserialization error for an invalid response envelope.
pub fn parse_object_response(
    value: &Value,
    title_property: &str,
    content_property: &str,
) -> Result<WeaviateObject, serde_json::Error> {
    let response: WeaviateObjectResponse = serde_json::from_value(value.clone())?;
    let properties = response.properties.unwrap_or(Value::Null);
    Ok(WeaviateObject {
        title: property_string(&properties, title_property),
        content: property_string(&properties, content_property).unwrap_or_default(),
        source: payload_source(&properties),
    })
}

fn map_object_to_hit(
    object: Value,
    title_property: &str,
    content_property: &str,
) -> Option<WeaviateHit> {
    let object_id = object
        .get("_additional")
        .and_then(|additional| additional.get("id"))
        .and_then(Value::as_str)?
        .to_string();
    let title = property_string(&object, title_property).unwrap_or_else(|| object_id.clone());
    let content = property_string(&object, content_property).unwrap_or_default();
    let score = object
        .get("_additional")
        .and_then(|additional| additional.get("certainty"))
        .and_then(Value::as_f64);
    Some(WeaviateHit {
        object_id,
        title,
        content,
        score,
        source: payload_source(&object),
    })
}

fn property_string(object: &Value, property: &str) -> Option<String> {
    object
        .get(property)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn payload_source(payload: &Value) -> Option<String> {
    payload
        .get("source")
        .or_else(|| payload.get("url"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

#[derive(Debug, Deserialize)]
struct WeaviateGraphqlResponse {
    data: Option<WeaviateGraphqlData>,
    #[serde(default)]
    errors: Option<Vec<WeaviateGraphqlError>>,
}

#[derive(Debug, Deserialize)]
struct WeaviateGraphqlData {
    #[serde(rename = "Get")]
    get: Option<serde_json::Map<String, Value>>,
}

#[derive(Debug, Deserialize)]
struct WeaviateGraphqlError {
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WeaviateObjectResponse {
    properties: Option<Value>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn identifiers_and_urls_are_validated() {
        assert!(validate_graphql_identifier("class name", "KnowledgeChunk").is_ok());
        assert!(validate_graphql_identifier("class name", "Chunk_2").is_ok());
        assert!(validate_graphql_identifier("class name", "").is_err());
        assert!(validate_graphql_identifier("class name", "Chunk{").is_err());
        assert!(validate_graphql_identifier("class name", &"a".repeat(65)).is_err());
        assert_eq!(
            ready_url("https://weaviate.example/"),
            "https://weaviate.example/v1/.well-known/ready"
        );
        assert_eq!(
            graphql_url("https://weaviate.example"),
            "https://weaviate.example/v1/graphql"
        );
        assert_eq!(
            object_url("https://weaviate.example/", "KnowledgeChunk", "rec-1").unwrap_or_default(),
            "https://weaviate.example/v1/objects/KnowledgeChunk/rec-1"
        );
        assert!(object_url("https://weaviate.example", "KnowledgeChunk", "../x").is_err());
        assert!(object_url("https://weaviate.example", "Bad Class", "rec-1").is_err());
    }

    #[test]
    fn near_text_body_parameterizes_query_and_splices_validated_identifiers() {
        let body =
            near_text_body("KnowledgeChunk", "title", "content", "hello", 3).unwrap_or(Value::Null);
        let graphql = body["query"].as_str().unwrap_or_default();
        assert!(graphql.contains("$concepts"));
        assert!(graphql.contains("KnowledgeChunk(nearText: { concepts: $concepts }"));
        assert_eq!(body["variables"]["concepts"][0], json!("hello"));
        assert_eq!(body["variables"]["limit"], json!(3));
        assert!(near_text_body("Bad Class", "title", "content", "hello", 3).is_err());
    }

    #[test]
    fn parses_hits_errors_and_objects() -> Result<(), serde_json::Error> {
        let root = json!({
            "data": {"Get": {"KnowledgeChunk": [{
                "title": "Policy Doc",
                "content": "policy snippet",
                "_additional": {"id": "rec-1", "certainty": 0.91}
            }]}}
        });
        let parsed = parse_search_response(&root, "KnowledgeChunk", "title", "content")?;
        assert!(parsed.errors.is_empty());
        assert_eq!(parsed.hits.len(), 1);
        assert_eq!(parsed.hits[0].object_id, "rec-1");
        assert_eq!(parsed.hits[0].title, "Policy Doc");
        assert_eq!(parsed.hits[0].score, Some(0.91));
        let failed = parse_search_response(
            &json!({"errors": [{"message": "bad"}]}),
            "KnowledgeChunk",
            "title",
            "content",
        )?;
        assert_eq!(failed.errors, vec!["bad"]);
        let object = parse_object_response(
            &json!({"properties": {"title": "T", "content": "C", "url": "https://example/doc"}}),
            "title",
            "content",
        )?;
        assert_eq!(object.title.as_deref(), Some("T"));
        assert_eq!(object.content, "C");
        assert_eq!(object.source.as_deref(), Some("https://example/doc"));
        Ok(())
    }
}

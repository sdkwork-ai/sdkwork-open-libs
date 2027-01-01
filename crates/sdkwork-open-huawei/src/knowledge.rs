//! Huawei Cloud AppStage Knowledge Center request and response helpers.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use sdkwork_open_core::HttpMethod;
use serde_json::{Value, json};

const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Default Huawei Cloud AppStage Knowledge Center base URL.
pub const KNOWLEDGE_DEFAULT_BASE_URL: &str = "https://aiae.appstage.myhuaweicloud.com";
/// Maximum search limit accepted by the knowledge retrieval endpoint.
pub const KNOWLEDGE_MAX_LIMIT: u32 = 100;

/// One materialized Huawei Cloud knowledge request.
#[derive(Clone, Debug, PartialEq)]
pub struct HuaweiKnowledgeRequest {
    /// HTTP method.
    pub method: HttpMethod,
    /// Absolute request URL.
    pub url: String,
    /// JSON request body.
    pub body: Value,
}

/// One normalized item returned by the Huawei knowledge retrieval endpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct HuaweiKnowledgeItem {
    /// Chunk identifier, or a stable fallback when Huawei omits it.
    pub chunk_id: String,
    /// Document title when reported.
    pub title: Option<String>,
    /// Chunk content.
    pub content: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
}

fn encode_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT).to_string()
}

/// Builds a Huawei Cloud knowledge search request.
#[must_use]
pub fn build_search_request(
    base_url: &str,
    knowledge_base_id: &str,
    query: &str,
    top_k: u32,
) -> HuaweiKnowledgeRequest {
    let limit = top_k.clamp(1, KNOWLEDGE_MAX_LIMIT);
    HuaweiKnowledgeRequest {
        method: HttpMethod::Post,
        url: format!(
            "{}/v1/knowledge-bases/{}/embed-datas",
            base_url.trim_end_matches('/'),
            encode_segment(knowledge_base_id)
        ),
        body: json!({
            "keyword": query,
            "limit": limit,
        }),
    }
}

/// Returns a provider error code when the response carries an error envelope.
#[must_use]
pub fn response_error_code(value: &Value) -> Option<&str> {
    value.get("error_code").and_then(Value::as_str)
}

/// Parses items from a Huawei knowledge retrieval response.
#[must_use]
pub fn parse_items(value: &Value) -> Vec<HuaweiKnowledgeItem> {
    data_items(value)
        .into_iter()
        .enumerate()
        .map(|(index, item)| HuaweiKnowledgeItem {
            chunk_id: string_at(item, &["id", "chunk_id", "chunkId"])
                .map(str::to_string)
                .unwrap_or_else(|| format!("chunk-{index}")),
            title: title_from_item(item),
            content: string_at(item, &["chunk", "content", "document", "text"])
                .unwrap_or_default()
                .to_string(),
            score: item
                .get("similarity")
                .and_then(Value::as_f64)
                .or_else(|| item.get("score").and_then(Value::as_f64)),
        })
        .collect()
}

fn data_items(value: &Value) -> Vec<&Value> {
    value
        .get("data")
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .or_else(|| {
            value
                .get("data")
                .and_then(|data| first_array(data, &["items", "records", "chunks"]))
                .map(|items| items.iter().collect())
        })
        .unwrap_or_default()
}

fn first_array<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Vec<Value>> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_array))
}

fn string_at<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn title_from_item(item: &Value) -> Option<String> {
    let metadata = item.get("metadata").filter(|value| value.is_object());
    metadata
        .and_then(|metadata| string_at(metadata, &["file_name", "fileName", "path", "title"]))
        .or_else(|| string_at(item, &["title", "file_name", "fileName"]))
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn builds_search_request_with_clamped_limit_and_encoded_id() {
        let request = build_search_request("https://aiae.appstage.example/", "kb/one", "hello", 0);
        assert_eq!(request.method, HttpMethod::Post);
        assert_eq!(
            request.url,
            "https://aiae.appstage.example/v1/knowledge-bases/kb%2Fone/embed-datas"
        );
        assert_eq!(request.body["keyword"], "hello");
        assert_eq!(request.body["limit"], 1);
    }

    #[test]
    fn parses_array_and_nested_item_shapes() {
        let root = json!({
            "data": [
                {"chunk_id": "c1", "chunk": "first", "similarity": 0.5, "metadata": {"file_name": "A.md"}},
                {"id": "c2", "text": "second"}
            ]
        });
        let items = parse_items(&root);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].chunk_id, "c1");
        assert_eq!(items[0].title.as_deref(), Some("A.md"));
        assert_eq!(items[0].score, Some(0.5));
        assert_eq!(items[1].content, "second");
        assert_eq!(
            response_error_code(&json!({"error_code": "bad"})),
            Some("bad")
        );
        assert_eq!(response_error_code(&json!({"data": []})), None);
    }
}

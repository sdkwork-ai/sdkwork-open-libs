//! Alibaba Cloud Model Studio Knowledge (Bailian) request and response helpers.

use serde_json::{Value, json};

/// Path for the index list health probe.
pub const KNOWLEDGE_HEALTH_PATH: &str = "/api/v1/indices/rag/index/list?page_number=1&page_size=1";
/// Path for RAG chunk retrieval.
pub const KNOWLEDGE_RETRIEVE_PATH: &str = "/api/v1/indices/rag/index/retrieve";
/// Path for chunk listing within a document.
pub const KNOWLEDGE_CHUNKLIST_PATH: &str = "/api/v1/indices/rag/index/chunklist";

/// One normalized knowledge item returned by Model Studio.
#[derive(Clone, Debug, PartialEq)]
pub struct AliyunKnowledgeItem {
    /// Chunk identifier or a stable fallback.
    pub chunk_id: String,
    /// Source document identifier when reported.
    pub document_id: Option<String>,
    /// Chunk or document title when reported.
    pub title: Option<String>,
    /// Chunk content.
    pub content: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
}

/// Builds the Model Studio health probe URL.
#[must_use]
pub fn health_url(base_url: &str) -> String {
    format!("{}{KNOWLEDGE_HEALTH_PATH}", base_url.trim_end_matches('/'))
}

/// Builds the Model Studio RAG retrieve URL.
#[must_use]
pub fn retrieve_url(base_url: &str) -> String {
    format!(
        "{}{KNOWLEDGE_RETRIEVE_PATH}",
        base_url.trim_end_matches('/')
    )
}

/// Builds the Model Studio chunk list URL.
#[must_use]
pub fn chunk_list_url(base_url: &str) -> String {
    format!(
        "{}{KNOWLEDGE_CHUNKLIST_PATH}",
        base_url.trim_end_matches('/')
    )
}

/// Builds the RAG retrieve request body.
#[must_use]
pub fn retrieve_body(index_id: &str, query: &str, top_k: u32) -> Value {
    json!({
        "index_id": index_id,
        "query": query,
        "top_k": top_k,
    })
}

/// Builds the chunk list request body.
#[must_use]
pub fn chunk_list_body(index_id: &str, document_id: &str, page_num: u32, page_size: u32) -> Value {
    json!({
        "indexId": index_id,
        "docId": document_id,
        "pageNum": page_num,
        "pageSize": page_size,
    })
}

/// Returns whether the Model Studio response envelope reports success.
#[must_use]
pub fn response_is_success(value: &Value) -> bool {
    if value.get("success").and_then(Value::as_bool) == Some(false) {
        return false;
    }
    if let Some(code) = value.get("code") {
        let ok = code
            .as_i64()
            .map(|code| code == 0)
            .or_else(|| {
                code.as_str().map(|code| {
                    matches!(
                        code.to_ascii_lowercase().as_str(),
                        "0" | "success" | "ok" | "200"
                    )
                })
            })
            .unwrap_or(false);
        if !ok {
            return false;
        }
    }
    true
}

/// Parses normalized items from a Model Studio response.
#[must_use]
pub fn parse_items(value: &Value) -> Vec<AliyunKnowledgeItem> {
    extract_nodes(value)
        .into_iter()
        .enumerate()
        .map(|(index, node)| AliyunKnowledgeItem {
            chunk_id: chunk_id_from_node(node, index),
            document_id: doc_id_from_node(node).map(str::to_string),
            title: title_from_node(node),
            content: content_from_node(node).unwrap_or_default(),
            score: score_from_node(node),
        })
        .collect()
}

fn extract_nodes(value: &Value) -> Vec<&Value> {
    if let Some(data) = value.get("data") {
        if let Some(nodes) = data.as_array() {
            return nodes.iter().collect();
        }
        if let Some(nodes) =
            first_array(data, &["nodes", "results", "chunks", "items", "documents"])
        {
            return nodes.iter().collect();
        }
    }
    first_array(value, &["nodes", "results", "chunks", "items", "documents"])
        .map(|nodes| nodes.iter().collect())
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

fn metadata_at(node: &Value) -> Option<&Value> {
    node.get("metadata").filter(|value| value.is_object())
}

fn doc_id_from_node(node: &Value) -> Option<&str> {
    string_at(node, &["doc_id", "docId", "document_id", "documentId"]).or_else(|| {
        metadata_at(node).and_then(|metadata| {
            string_at(
                metadata,
                &[
                    "doc_id",
                    "docId",
                    "document_id",
                    "documentId",
                    "file_id",
                    "fileId",
                ],
            )
        })
    })
}

fn chunk_id_from_node(node: &Value, index: usize) -> String {
    string_at(node, &["chunk_id", "chunkId", "id", "node_id", "nodeId"])
        .or_else(|| {
            metadata_at(node)
                .and_then(|metadata| string_at(metadata, &["_id", "chunk_id", "chunkId", "id"]))
        })
        .map(str::to_string)
        .unwrap_or_else(|| format!("chunk-{index}"))
}

fn title_from_node(node: &Value) -> Option<String> {
    string_at(node, &["title", "document_name", "documentName", "name"])
        .or_else(|| {
            metadata_at(node).and_then(|metadata| {
                string_at(
                    metadata,
                    &["file_name", "fileName", "title", "name", "path"],
                )
            })
        })
        .map(str::to_string)
}

fn content_from_node(node: &Value) -> Option<String> {
    string_at(
        node,
        &[
            "text",
            "content",
            "snippet",
            "chunk",
            "origin_text",
            "originText",
        ],
    )
    .or_else(|| metadata_at(node).and_then(|metadata| string_at(metadata, &["text", "content"])))
    .map(str::to_string)
}

fn score_from_node(node: &Value) -> Option<f64> {
    node.get("score").and_then(Value::as_f64).or_else(|| {
        metadata_at(node).and_then(|metadata| metadata.get("score").and_then(Value::as_f64))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn builds_urls_and_request_bodies() {
        assert_eq!(
            health_url("https://bailian.example/"),
            "https://bailian.example/api/v1/indices/rag/index/list?page_number=1&page_size=1"
        );
        assert_eq!(
            retrieve_url("https://bailian.example"),
            "https://bailian.example/api/v1/indices/rag/index/retrieve"
        );
        assert_eq!(
            chunk_list_url("https://bailian.example/"),
            "https://bailian.example/api/v1/indices/rag/index/chunklist"
        );
        let body = retrieve_body("idx-1", "hello", 5);
        assert_eq!(body["index_id"], json!("idx-1"));
        assert_eq!(body["query"], json!("hello"));
        assert_eq!(body["top_k"], json!(5));
        let chunks = chunk_list_body("idx-1", "doc-1", 1, 100);
        assert_eq!(chunks["indexId"], json!("idx-1"));
        assert_eq!(chunks["docId"], json!("doc-1"));
    }

    #[test]
    fn success_envelope_accepts_documented_code_shapes() {
        assert!(response_is_success(&json!({"data": []})));
        assert!(response_is_success(&json!({"code": 0})));
        assert!(response_is_success(&json!({"code": "success"})));
        assert!(response_is_success(&json!({"code": "200"})));
        assert!(!response_is_success(&json!({"success": false})));
        assert!(!response_is_success(&json!({"code": 1})));
        assert!(!response_is_success(&json!({"code": "invalid"})));
    }

    #[test]
    fn parses_items_from_array_and_nested_shapes() {
        let root = json!({
            "data": [
                {"chunk_id": "c1", "doc_id": "d1", "text": "first", "score": 0.5, "metadata": {"file_name": "A.md"}},
                {"id": "c2", "metadata": {"_id": "c2-meta", "content": "second"}}
            ]
        });
        let items = parse_items(&root);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].chunk_id, "c1");
        assert_eq!(items[0].document_id.as_deref(), Some("d1"));
        assert_eq!(items[0].title.as_deref(), Some("A.md"));
        assert_eq!(items[0].content, "first");
        assert_eq!(items[0].score, Some(0.5));
        assert_eq!(items[1].chunk_id, "c2-meta");
        assert_eq!(items[1].content, "second");
    }
}

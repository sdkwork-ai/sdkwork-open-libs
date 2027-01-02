//! Volcengine VikingDB knowledge request and response helpers.

use serde_json::{Value, json};

/// Path for the knowledge collection search endpoint.
pub const KNOWLEDGE_SEARCH_PATH: &str = "/api/knowledge/collection/search_knowledge";
/// Path for the knowledge point info endpoint.
pub const KNOWLEDGE_POINT_INFO_PATH: &str = "/api/knowledge/point/info";

/// One normalized item returned by the VikingDB search endpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct VolcengineKnowledgeItem {
    /// Knowledge point identifier or a stable fallback.
    pub point_id: String,
    /// Source document identifier when reported.
    pub document_id: Option<String>,
    /// Chunk or document title when reported.
    pub title: Option<String>,
    /// Chunk content.
    pub content: String,
    /// Similarity score when reported.
    pub score: Option<f64>,
}

/// One normalized knowledge point returned by the point info endpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct VolcengineKnowledgePoint {
    /// Chunk or document title when reported.
    pub title: Option<String>,
    /// Chunk content.
    pub content: String,
    /// Source URI when reported.
    pub source: Option<String>,
}

/// Builds the search endpoint URL.
#[must_use]
pub fn search_url(base_url: &str) -> String {
    format!("{}{KNOWLEDGE_SEARCH_PATH}", base_url.trim_end_matches('/'))
}

/// Builds the point info endpoint URL.
#[must_use]
pub fn point_info_url(base_url: &str) -> String {
    format!(
        "{}{KNOWLEDGE_POINT_INFO_PATH}",
        base_url.trim_end_matches('/')
    )
}

/// Builds the search request body.
#[must_use]
pub fn search_body(knowledge_base_id: &str, project: &str, query: &str, top_k: u32) -> Value {
    json!({
        "resource_id": knowledge_base_id,
        "project": project,
        "query": query,
        "query_param": {
            "limit": top_k,
        },
    })
}

/// Builds the point info request body.
#[must_use]
pub fn point_info_body(knowledge_base_id: &str, project: &str, point_id: &str) -> Value {
    json!({
        "resource_id": knowledge_base_id,
        "project": project,
        "point_id": point_id,
    })
}

/// Returns whether the VikingDB response reports success.
#[must_use]
pub fn response_is_success(value: &Value) -> bool {
    if let Some(code) = value.get("code") {
        return code
            .as_i64()
            .map(|code| code == 0)
            .or_else(|| code.as_str().map(|code| code == "0"))
            .unwrap_or(false);
    }
    true
}

/// Parses normalized search items from a VikingDB response.
#[must_use]
pub fn parse_items(value: &Value) -> Vec<VolcengineKnowledgeItem> {
    extract_result_list(value)
        .into_iter()
        .enumerate()
        .map(|(index, item)| VolcengineKnowledgeItem {
            point_id: point_id_from_item(item, index),
            document_id: doc_id_from_item(item).map(str::to_string),
            title: title_from_object(item),
            content: content_from_object(item).unwrap_or_default(),
            score: score_from_item(item),
        })
        .collect()
}

/// Parses the `data` object answered by the point info endpoint.
#[must_use]
pub fn parse_point(value: &Value) -> Option<VolcengineKnowledgePoint> {
    let data = value.get("data").filter(|data| data.is_object())?;
    Some(VolcengineKnowledgePoint {
        title: title_from_object(data),
        content: content_from_object(data).unwrap_or_default(),
        source: string_at(data, &["source"]).map(str::to_string),
    })
}

fn extract_result_list(value: &Value) -> Vec<&Value> {
    let data = value.get("data");
    data.and_then(|data| first_array(data, &["result_list", "resultList", "results", "items"]))
        .or_else(|| first_array(value, &["result_list", "resultList", "results", "items"]))
        .map(|items| items.iter().collect())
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

fn metadata_at(value: &Value) -> Option<&Value> {
    value
        .get("metadata")
        .filter(|metadata| metadata.is_object())
}

fn title_from_object(value: &Value) -> Option<String> {
    string_at(
        value,
        &[
            "chunk_title",
            "chunkTitle",
            "doc_name",
            "docName",
            "title",
            "name",
        ],
    )
    .or_else(|| {
        metadata_at(value).and_then(|metadata| {
            string_at(
                metadata,
                &["file_name", "fileName", "title", "name", "path"],
            )
        })
    })
    .map(str::to_string)
}

fn content_from_object(value: &Value) -> Option<String> {
    string_at(
        value,
        &[
            "content",
            "origin_text",
            "originText",
            "md_content",
            "mdContent",
            "text",
            "chunk",
        ],
    )
    .or_else(|| metadata_at(value).and_then(|metadata| string_at(metadata, &["content", "text"])))
    .map(str::to_string)
}

fn point_id_from_item(item: &Value, index: usize) -> String {
    string_at(item, &["point_id", "pointId", "id"])
        .or_else(|| {
            metadata_at(item)
                .and_then(|metadata| string_at(metadata, &["point_id", "pointId", "id"]))
        })
        .map(str::to_string)
        .unwrap_or_else(|| format!("point-{index}"))
}

fn doc_id_from_item(item: &Value) -> Option<&str> {
    string_at(item, &["doc_id", "docId", "document_id", "documentId"]).or_else(|| {
        metadata_at(item).and_then(|metadata| {
            string_at(metadata, &["doc_id", "docId", "document_id", "documentId"])
        })
    })
}

fn score_from_item(item: &Value) -> Option<f64> {
    item.get("score")
        .and_then(Value::as_f64)
        .or_else(|| item.get("rerank_score").and_then(Value::as_f64))
        .or_else(|| item.get("rerankScore").and_then(Value::as_f64))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn builds_urls_and_request_bodies() {
        assert_eq!(
            search_url("https://viking.example/"),
            "https://viking.example/api/knowledge/collection/search_knowledge"
        );
        assert_eq!(
            point_info_url("https://viking.example"),
            "https://viking.example/api/knowledge/point/info"
        );
        let body = search_body("kb-1", "default", "hello", 3);
        assert_eq!(body["resource_id"], json!("kb-1"));
        assert_eq!(body["project"], json!("default"));
        assert_eq!(body["query_param"]["limit"], json!(3));
        let point = point_info_body("kb-1", "default", "p-1");
        assert_eq!(point["point_id"], json!("p-1"));
    }

    #[test]
    fn success_envelope_accepts_zero_code() {
        assert!(response_is_success(&json!({"data": {}})));
        assert!(response_is_success(&json!({"code": 0})));
        assert!(response_is_success(&json!({"code": "0"})));
        assert!(!response_is_success(&json!({"code": 1})));
        assert!(!response_is_success(&json!({"code": "bad"})));
    }

    #[test]
    fn parses_search_items_and_points() {
        let root = json!({
            "data": {"result_list": [
                {"point_id": "p1", "doc_id": "d1", "content": "first", "rerank_score": 0.7, "metadata": {"file_name": "A.md"}},
                {"metadata": {"point_id": "p2-meta", "text": "second"}}
            ]}
        });
        let items = parse_items(&root);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].point_id, "p1");
        assert_eq!(items[0].document_id.as_deref(), Some("d1"));
        assert_eq!(items[0].content, "first");
        assert_eq!(items[0].score, Some(0.7));
        assert_eq!(items[1].point_id, "p2-meta");
        let point =
            parse_point(&json!({"data": {"title": "T", "content": "C", "source": "s3://a"}}));
        assert_eq!(point.as_ref().and_then(|p| p.title.as_deref()), Some("T"));
        assert_eq!(point.as_ref().map(|p| p.content.as_str()), Some("C"));
        assert_eq!(
            point.as_ref().and_then(|p| p.source.as_deref()),
            Some("s3://a")
        );
    }
}

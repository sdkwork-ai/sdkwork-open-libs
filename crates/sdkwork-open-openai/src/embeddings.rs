//! OpenAI embeddings endpoint, request, and response helpers.

use serde_json::{Value, json};

/// OpenAI embeddings endpoint path.
pub const OPENAI_EMBEDDINGS_PATH: &str = "/embeddings";

/// Builds the embeddings endpoint URL for a base URL.
#[must_use]
pub fn embeddings_url(base_url: &str) -> String {
    format!(
        "{}{}",
        base_url.trim_end_matches('/'),
        OPENAI_EMBEDDINGS_PATH
    )
}

/// Builds the single-input embeddings request body.
#[must_use]
pub fn build_embeddings_request(model: &str, input: &str) -> Value {
    json!({
        "model": model,
        "input": [input],
    })
}

/// Builds a batched embeddings request body; input order is preserved.
#[must_use]
pub fn build_batch_embeddings_request(model: &str, inputs: &[String]) -> Value {
    json!({
        "model": model,
        "input": inputs,
    })
}

/// Extracts and unit-normalizes the first embedding vector from a response.
///
/// # Errors
///
/// Returns a message when the response shape is missing, the vector is empty,
/// contains a non-numeric component, or has zero magnitude.
pub fn parse_embeddings_response(payload: &Value) -> Result<Vec<f32>, String> {
    let embedding = payload
        .get("data")
        .and_then(Value::as_array)
        .and_then(|data| data.first())
        .and_then(|first| first.get("embedding"));
    parse_embedding_vector(embedding)
}

/// Extracts and unit-normalizes every embedding in `data` order.
///
/// # Errors
///
/// Returns a message when `data` is missing or any entry's embedding is
/// missing, empty, non-numeric, or has zero magnitude.
pub fn parse_batch_embeddings_response(payload: &Value) -> Result<Vec<Vec<f32>>, String> {
    let data = payload
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "embedding response is missing data".to_string())?;
    data.iter()
        .map(|entry| parse_embedding_vector(entry.get("embedding")))
        .collect()
}

fn parse_embedding_vector(embedding: Option<&Value>) -> Result<Vec<f32>, String> {
    let vector = embedding
        .and_then(Value::as_array)
        .ok_or_else(|| "embedding response is missing data[0].embedding".to_string())?;
    let mut vector = vector
        .iter()
        .map(|component| {
            component
                .as_f64()
                .map(|component| component as f32)
                .ok_or_else(|| "embedding vector contains a non-numeric component".to_string())
        })
        .collect::<Result<Vec<f32>, String>>()?;
    if vector.is_empty() {
        return Err("embedding vector is empty".to_string());
    }
    let norm = vector
        .iter()
        .map(|component| (*component as f64) * (*component as f64))
        .sum::<f64>()
        .sqrt();
    if !norm.is_finite() || norm <= f64::EPSILON {
        return Err("embedding vector has zero magnitude".to_string());
    }
    let norm = norm as f32;
    for component in &mut vector {
        *component /= norm;
    }
    Ok(vector)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_embeddings_urls_and_requests() {
        assert_eq!(
            embeddings_url("https://api.example.com/v1/"),
            "https://api.example.com/v1/embeddings"
        );
        let single = build_embeddings_request("text-embedding-3-small", "hello");
        assert_eq!(single["model"], json!("text-embedding-3-small"));
        assert_eq!(single["input"][0], json!("hello"));
        let batch = build_batch_embeddings_request(
            "text-embedding-3-small",
            &["a".to_string(), "b".to_string()],
        );
        assert_eq!(batch["input"], json!(["a", "b"]));
    }

    #[test]
    fn parses_and_normalizes_single_and_batch_embeddings() -> Result<(), String> {
        let single = parse_embeddings_response(&json!({
            "data": [{"index": 0, "embedding": [3.0, 4.0]}]
        }))?;
        assert!((single[0] - 0.6).abs() < 1e-6);
        assert!((single[1] - 0.8).abs() < 1e-6);

        let batch = parse_batch_embeddings_response(&json!({
            "data": [
                {"index": 0, "embedding": [3.0, 4.0]},
                {"index": 1, "embedding": [0.0, 2.0]}
            ]
        }))?;
        assert_eq!(batch.len(), 2);
        assert!((batch[1][1] - 1.0).abs() < 1e-6);
        Ok(())
    }

    #[test]
    fn rejects_malformed_embeddings() {
        assert!(parse_embeddings_response(&json!({})).is_err());
        assert!(parse_embeddings_response(&json!({"data": []})).is_err());
        assert!(parse_embeddings_response(&json!({"data": [{"embedding": ["x"]}]})).is_err());
        assert!(parse_embeddings_response(&json!({"data": [{"embedding": []}]})).is_err());
        assert!(parse_embeddings_response(&json!({"data": [{"embedding": [0.0, 0.0]}]})).is_err());
        assert!(parse_batch_embeddings_response(&json!({})).is_err());
        assert!(parse_batch_embeddings_response(&json!({"data": [{}]})).is_err());
    }
}

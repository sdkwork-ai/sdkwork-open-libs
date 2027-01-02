//! OpenAI chat completions endpoint, request, and response helpers.

use serde_json::{Value, json};

/// OpenAI chat completions endpoint path.
pub const OPENAI_CHAT_COMPLETIONS_PATH: &str = "/chat/completions";

/// Builds the chat completions endpoint URL for a base URL.
#[must_use]
pub fn chat_completions_url(base_url: &str) -> String {
    format!(
        "{}{}",
        base_url.trim_end_matches('/'),
        OPENAI_CHAT_COMPLETIONS_PATH
    )
}

/// Builds a single-turn chat completions request body.
///
/// When `json_response` is true the request asks for `response_format`
/// `json_object`.
#[must_use]
pub fn build_chat_request(model: &str, prompt: &str, json_response: bool) -> Value {
    let mut body = json!({
        "model": model,
        "messages": [
            { "role": "user", "content": prompt }
        ],
    });
    if json_response {
        body["response_format"] = json!({ "type": "json_object" });
    }
    body
}

/// Extracts the first assistant message content from a chat response.
///
/// # Errors
///
/// Returns a message when `choices[0].message.content` is missing.
pub fn parse_chat_response(payload: &Value) -> Result<String, String> {
    let content = payload
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|first| first.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .ok_or_else(|| "chat response is missing choices[0].message.content".to_string())?;
    Ok(content.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_chat_urls_and_requests() {
        assert_eq!(
            chat_completions_url("https://api.example.com/v1/"),
            "https://api.example.com/v1/chat/completions"
        );
        let body = build_chat_request("gpt-4o-mini", "extract facts", true);
        assert_eq!(body["model"], json!("gpt-4o-mini"));
        assert_eq!(body["messages"][0]["content"], json!("extract facts"));
        assert_eq!(body["response_format"]["type"], json!("json_object"));
        let plain = build_chat_request("gpt-4o-mini", "hello", false);
        assert!(plain.get("response_format").is_none());
    }

    #[test]
    fn parses_chat_content_and_rejects_malformed_responses() -> Result<(), String> {
        let payload = json!({
            "choices": [{"message": {"role": "assistant", "content": "{\"memory\":[]}"}}]
        });
        assert_eq!(parse_chat_response(&payload)?, "{\"memory\":[]}");
        assert!(parse_chat_response(&json!({})).is_err());
        assert!(parse_chat_response(&json!({"choices": []})).is_err());
        Ok(())
    }
}

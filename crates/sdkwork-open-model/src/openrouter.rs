//! OpenRouter endpoint metadata.

/// OpenRouter web origin.
pub const OPENROUTER_WEB_ORIGIN: &str = "https://openrouter.ai";
/// OpenRouter API root used by Anthropic-compatible clients.
pub const OPENROUTER_API_ORIGIN: &str = "https://openrouter.ai/api";
/// OpenRouter OpenAI-compatible API base URL.
pub const OPENROUTER_API_BASE_URL: &str = "https://openrouter.ai/api/v1";
/// OpenRouter API key management page.
pub const OPENROUTER_KEYS_URL: &str = "https://openrouter.ai/keys";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openrouter_endpoints_are_https_and_consistent() {
        assert!(OPENROUTER_WEB_ORIGIN.starts_with("https://"));
        assert!(OPENROUTER_API_ORIGIN.starts_with(OPENROUTER_WEB_ORIGIN));
        assert!(OPENROUTER_API_BASE_URL.starts_with(OPENROUTER_API_ORIGIN));
        assert!(OPENROUTER_KEYS_URL.starts_with(OPENROUTER_WEB_ORIGIN));
    }
}

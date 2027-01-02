//! Google Gemini API endpoint metadata.

/// Google Gemini API origin.
pub const GEMINI_API_ORIGIN: &str = "https://generativelanguage.googleapis.com";
/// Google Gemini OpenAI-compatible base URL.
pub const GEMINI_OPENAI_COMPATIBLE_BASE_URL: &str =
    "https://generativelanguage.googleapis.com/v1beta/openai";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_endpoints_are_https_and_consistent() {
        assert!(GEMINI_API_ORIGIN.starts_with("https://"));
        assert!(GEMINI_OPENAI_COMPATIBLE_BASE_URL.starts_with(GEMINI_API_ORIGIN));
    }
}

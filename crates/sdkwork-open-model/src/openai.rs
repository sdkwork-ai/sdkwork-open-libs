//! OpenAI API endpoint metadata.
//!
//! These values are the provider origins and common endpoint URLs used by
//! SDKWork consumers. They are metadata only; provider protocol clients live
//! in platform crates that compose this module.

/// OpenAI API origin.
pub const OPENAI_API_ORIGIN: &str = "https://api.openai.com";
/// OpenAI API version 1 base URL.
pub const OPENAI_API_BASE_URL: &str = "https://api.openai.com/v1";
/// OpenAI text-to-speech synthesis endpoint.
pub const OPENAI_TTS_SPEECH_URL: &str = "https://api.openai.com/v1/audio/speech";
/// OpenAI models list endpoint.
pub const OPENAI_MODELS_URL: &str = "https://api.openai.com/v1/models";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openai_endpoints_are_https_and_consistent() {
        assert!(OPENAI_API_ORIGIN.starts_with("https://"));
        assert!(OPENAI_API_BASE_URL.starts_with(OPENAI_API_ORIGIN));
        assert!(OPENAI_TTS_SPEECH_URL.starts_with(OPENAI_API_BASE_URL));
        assert!(OPENAI_MODELS_URL.starts_with(OPENAI_API_BASE_URL));
    }
}

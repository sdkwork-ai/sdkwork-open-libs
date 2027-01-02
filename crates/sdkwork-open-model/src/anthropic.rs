//! Anthropic API endpoint metadata.

/// Anthropic API origin.
pub const ANTHROPIC_API_ORIGIN: &str = "https://api.anthropic.com";
/// Anthropic API version 1 base URL.
pub const ANTHROPIC_API_BASE_URL: &str = "https://api.anthropic.com/v1";
/// Anthropic Messages API endpoint.
pub const ANTHROPIC_MESSAGES_URL: &str = "https://api.anthropic.com/v1/messages";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anthropic_endpoints_are_https_and_consistent() {
        assert!(ANTHROPIC_API_ORIGIN.starts_with("https://"));
        assert!(ANTHROPIC_API_BASE_URL.starts_with(ANTHROPIC_API_ORIGIN));
        assert!(ANTHROPIC_MESSAGES_URL.starts_with(ANTHROPIC_API_BASE_URL));
    }
}

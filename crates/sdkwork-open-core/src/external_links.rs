//! Display-only external links used by operator and admin interfaces.
//!
//! These URLs open public websites or consoles; they are not provider API
//! endpoints and carry no credentials or protocol behavior.

/// Public Amazon marketplace search URL prefix.
pub const AMAZON_SEARCH_URL: &str = "https://www.amazon.com/s?k=";
/// Slack app management console.
pub const SLACK_APP_CONSOLE_URL: &str = "https://api.slack.com/apps";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_links_are_https() {
        assert!(AMAZON_SEARCH_URL.starts_with("https://"));
        assert!(SLACK_APP_CONSOLE_URL.starts_with("https://"));
    }
}

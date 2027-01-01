//! Postmark transactional email adapter.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult};

/// Postmark API base URL.
pub const POSTMARK_API_BASE: &str = "https://api.postmarkapp.com";

/// Postmark email client.
#[derive(Clone)]
pub struct PostmarkClient {
    server_token: String,
    transport: Arc<dyn HttpTransport>,
    base_url: String,
    message_stream: String,
}

impl fmt::Debug for PostmarkClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PostmarkClient")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl PostmarkClient {
    /// Creates a client with the production endpoint.
    #[must_use]
    pub fn new(server_token: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            server_token: server_token.into(),
            transport,
            base_url: POSTMARK_API_BASE.to_string(),
            message_stream: "outbound".to_string(),
        }
    }
    /// Replaces the API base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }
    /// Sets the Postmark message stream.
    #[must_use]
    pub fn with_message_stream(mut self, stream: impl Into<String>) -> Self {
        self.message_stream = stream.into();
        self
    }
}

#[async_trait]
impl EmailSender for PostmarkClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let body = serde_json::json!({
            "From": message.from,
            "To": message.to.join(", "),
            "Cc": message.cc.join(", "),
            "Bcc": message.bcc.join(", "),
            "ReplyTo": message.reply_to.clone().unwrap_or_default(),
            "Subject": message.subject,
            "TextBody": message.text.clone().unwrap_or_default(),
            "HtmlBody": message.html.clone().unwrap_or_default(),
            "MessageStream": self.message_stream
        });
        let request = HttpRequest::new(HttpMethod::Post, format!("{}/email", self.base_url))
            .header("X-Postmark-Server-Token", &self.server_token)
            .header("Accept", "application/json")
            .json_body(&body)?;
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "POSTMARK_HTTP_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let value: serde_json::Value =
            serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
        if value
            .get("ErrorCode")
            .and_then(|item| item.as_i64())
            .unwrap_or(0)
            != 0
        {
            return Err(Error::provider(
                "POSTMARK_PROVIDER_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        Ok(MessageSendResult {
            message_id: value
                .get("MessageID")
                .and_then(|item| item.as_str())
                .map(str::to_string),
            accepted: true,
            accepted_count: message.to.len() as u32,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use std::collections::BTreeMap;

    #[tokio::test]
    async fn sends_a_postmark_message() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "ErrorCode": 0, "MessageID": "pm-1" }))
            .expect("response");
        let client = PostmarkClient::new("pm-token", transport.clone());
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: vec!["b@example.com".into()],
            subject: "Hi".into(),
            text: Some("Body".into()),
            template_data: BTreeMap::new(),
            ..EmailMessage::default()
        };
        let result = client.send_email(&message).await.expect("send");
        assert_eq!(result.message_id.as_deref(), Some("pm-1"));
        assert!(
            transport
                .last_request()
                .expect("request")
                .headers
                .iter()
                .any(|(name, value)| name == "X-Postmark-Server-Token" && value == "pm-token")
        );
    }
}

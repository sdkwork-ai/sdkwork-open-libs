//! Resend email delivery adapter.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult};

/// Resend API base URL.
pub const RESEND_API_BASE: &str = "https://api.resend.com";

/// Resend email client.
#[derive(Clone)]
pub struct ResendClient {
    api_key: String,
    transport: Arc<dyn HttpTransport>,
    base_url: String,
}

impl fmt::Debug for ResendClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResendClient")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl ResendClient {
    /// Creates a client with the production endpoint.
    #[must_use]
    pub fn new(api_key: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            api_key: api_key.into(),
            transport,
            base_url: RESEND_API_BASE.to_string(),
        }
    }
    /// Replaces the API base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }
}

#[async_trait]
impl EmailSender for ResendClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let mut body = serde_json::json!({
            "from": message.from,
            "to": message.to,
            "subject": message.subject
        });
        if !message.cc.is_empty() {
            body["cc"] = serde_json::json!(message.cc);
        }
        if !message.bcc.is_empty() {
            body["bcc"] = serde_json::json!(message.bcc);
        }
        if let Some(reply_to) = &message.reply_to {
            body["reply_to"] = serde_json::json!(reply_to);
        }
        if let Some(text) = &message.text {
            body["text"] = serde_json::json!(text);
        }
        if let Some(html) = &message.html {
            body["html"] = serde_json::json!(html);
        }
        let request = HttpRequest::new(HttpMethod::Post, format!("{}/emails", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "application/json")
            .json_body(&body)?;
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            let body = response.text_lossy();
            return Err(Error::provider(
                "RESEND_HTTP_ERROR",
                body.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let text = response.text_lossy();
        let id = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|value| {
                value
                    .get("id")
                    .and_then(|item| item.as_str())
                    .map(str::to_string)
            });
        Ok(MessageSendResult {
            message_id: id,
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
    async fn sends_a_resend_message() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "id": "resend-1" }))
            .expect("response");
        let client = ResendClient::new("re-key", transport.clone());
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: vec!["b@example.com".into()],
            subject: "Hi".into(),
            html: Some("<p>Hi</p>".into()),
            template_data: BTreeMap::new(),
            ..EmailMessage::default()
        };
        let result = client.send_email(&message).await.expect("send");
        assert_eq!(result.message_id.as_deref(), Some("resend-1"));
        assert!(
            transport
                .last_request()
                .expect("request")
                .url
                .ends_with("/emails")
        );
    }
}

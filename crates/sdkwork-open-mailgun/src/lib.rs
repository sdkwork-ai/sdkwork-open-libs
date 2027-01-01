//! Mailgun email delivery adapter.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine as _;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult};
use url::form_urlencoded;

/// Mailgun v3 API base URL.
pub const MAILGUN_API_BASE: &str = "https://api.mailgun.net/v3";

/// Mailgun email client.
#[derive(Clone)]
pub struct MailgunClient {
    api_key: String,
    domain: String,
    transport: Arc<dyn HttpTransport>,
    base_url: String,
}

impl fmt::Debug for MailgunClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MailgunClient")
            .field("domain", &self.domain)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl MailgunClient {
    /// Creates a client with the production endpoint.
    #[must_use]
    pub fn new(
        api_key: impl Into<String>,
        domain: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            api_key: api_key.into(),
            domain: domain.into(),
            transport,
            base_url: MAILGUN_API_BASE.to_string(),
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
impl EmailSender for MailgunClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let body = {
            let mut form = form_urlencoded::Serializer::new(String::new());
            form.append_pair("from", &message.from);
            form.append_pair("to", &message.to.join(","));
            if !message.cc.is_empty() {
                form.append_pair("cc", &message.cc.join(","));
            }
            if !message.bcc.is_empty() {
                form.append_pair("bcc", &message.bcc.join(","));
            }
            if let Some(reply_to) = &message.reply_to {
                form.append_pair("h:Reply-To", reply_to);
            }
            form.append_pair("subject", &message.subject);
            if let Some(text) = &message.text {
                form.append_pair("text", text);
            }
            if let Some(html) = &message.html {
                form.append_pair("html", html);
            }
            form.finish()
        };
        let url = format!("{}/{}/messages", self.base_url, self.domain);
        let auth =
            base64::engine::general_purpose::STANDARD.encode(format!("api:{}", self.api_key));
        let request = HttpRequest::new(HttpMethod::Post, url)
            .header("Authorization", format!("Basic {auth}"))
            .raw_body(body.into_bytes(), "application/x-www-form-urlencoded");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "MAILGUN_HTTP_ERROR",
                text.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let value: serde_json::Value =
            serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
        Ok(MessageSendResult {
            message_id: value
                .get("id")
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
    async fn sends_a_mailgun_message() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&serde_json::json!({ "id": "<mg-1>" }))
            .expect("response");
        let client = MailgunClient::new("mg-key", "mg.example.com", transport.clone());
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: vec!["b@example.com".into()],
            subject: "Hi".into(),
            text: Some("Body".into()),
            template_data: BTreeMap::new(),
            ..EmailMessage::default()
        };
        let result = client.send_email(&message).await.expect("send");
        assert_eq!(result.message_id.as_deref(), Some("<mg-1>"));
        let request = transport.last_request().expect("request");
        assert!(request.url.ends_with("/mg.example.com/messages"));
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value.starts_with("Basic "))
        );
    }
}

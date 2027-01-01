//! SendGrid email delivery adapter.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult};
use serde_json::json;

/// SendGrid v3 mail send endpoint.
pub const SENDGRID_API_BASE: &str = "https://api.sendgrid.com";

/// SendGrid email client.
#[derive(Clone)]
pub struct SendGridClient {
    api_key: String,
    transport: Arc<dyn HttpTransport>,
    base_url: String,
}

impl fmt::Debug for SendGridClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SendGridClient")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl SendGridClient {
    /// Creates a client with the production endpoint.
    #[must_use]
    pub fn new(api_key: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            api_key: api_key.into(),
            transport,
            base_url: SENDGRID_API_BASE.to_string(),
        }
    }

    /// Replaces the API base URL (for a compatible gateway or test endpoint).
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }
}

fn split_from(value: &str) -> (String, Option<String>) {
    if let Some((name, rest)) = value.rsplit_once('<') {
        if let Some(email) = rest.strip_suffix('>') {
            let name = name.trim();
            if !name.is_empty() && !email.trim().is_empty() {
                return (email.trim().to_string(), Some(name.to_string()));
            }
        }
    }
    (value.trim().to_string(), None)
}

fn payload(message: &EmailMessage) -> serde_json::Value {
    let (from_email, from_name) = split_from(&message.from);
    let mut personalization = json!({
        "to": message.to.iter().map(|email| json!({ "email": email })).collect::<Vec<_>>()
    });
    if !message.cc.is_empty() {
        personalization["cc"] = json!(
            message
                .cc
                .iter()
                .map(|email| json!({ "email": email }))
                .collect::<Vec<_>>()
        );
    }
    if !message.bcc.is_empty() {
        personalization["bcc"] = json!(
            message
                .bcc
                .iter()
                .map(|email| json!({ "email": email }))
                .collect::<Vec<_>>()
        );
    }
    let mut body = json!({
        "personalizations": [personalization],
        "from": { "email": from_email },
        "subject": message.subject
    });
    if let Some(name) = from_name {
        body["from"]["name"] = json!(name);
    }
    if let Some(reply_to) = &message.reply_to {
        body["reply_to"] = json!({ "email": reply_to });
    }
    if let Some(template_id) = &message.template_id {
        body["template_id"] = json!(template_id);
        if !message.template_data.is_empty() {
            body["personalizations"][0]["dynamic_template_data"] = json!(message.template_data);
        }
    } else {
        let mut content = Vec::new();
        if let Some(text) = &message.text {
            content.push(json!({ "type": "text/plain", "value": text }));
        }
        if let Some(html) = &message.html {
            content.push(json!({ "type": "text/html", "value": html }));
        }
        body["content"] = json!(content);
    }
    body
}

#[async_trait]
impl EmailSender for SendGridClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        if message.to.is_empty() {
            return Err(Error::InvalidInput(
                "email recipient is required".to_string(),
            ));
        }
        let request = HttpRequest::new(HttpMethod::Post, format!("{}/v3/mail/send", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "application/json")
            .json_body(&payload(message))?;
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            let body = response.text_lossy();
            return Err(Error::provider(
                "SENDGRID_HTTP_ERROR",
                body.chars().take(300).collect::<String>(),
                Some(response.status),
            ));
        }
        let id = response.header("x-message-id").map(str::to_string);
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
    async fn sends_a_bearer_authenticated_message() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(202, Vec::new(), "application/json");
        let client = SendGridClient::new("sg-key", transport.clone());
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: vec!["b@example.com".into()],
            subject: "Hi".into(),
            text: Some("Body".into()),
            template_data: BTreeMap::new(),
            ..EmailMessage::default()
        };
        let result = client.send_email(&message).await.expect("send");
        assert!(result.accepted);
        assert_eq!(result.accepted_count, 1);
        let request = transport.last_request().expect("request");
        assert_eq!(request.url, "https://api.sendgrid.com/v3/mail/send");
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer sg-key")
        );
    }
}

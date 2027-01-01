//! SMTP email transport adapter.

#![warn(missing_docs)]

use std::fmt;

use async_trait::async_trait;
use lettre::message::{Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use sdkwork_open_core::{Error, Result};
use sdkwork_open_messaging::{EmailMessage, EmailSender, MessageSendResult};
use tokio::time::{Duration, sleep};

/// SMTP connection configuration.
#[derive(Clone, PartialEq, Eq)]
pub struct SmtpConfig {
    /// SMTP server host.
    pub host: String,
    /// SMTP server port.
    pub port: u16,
    /// Whether TLS should be used.
    pub use_tls: bool,
    /// Whether TLS is implicit (SMTPS / port 465) instead of STARTTLS.
    pub implicit_tls: bool,
    /// Optional SMTP username.
    pub username: Option<String>,
    /// Optional SMTP password.
    pub password: Option<String>,
    /// Default sender address.
    pub from_email: String,
    /// Maximum send attempts (including the first attempt).
    pub max_send_retries: u32,
}

impl Default for SmtpConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 587,
            use_tls: true,
            implicit_tls: false,
            username: None,
            password: None,
            from_email: String::new(),
            max_send_retries: 3,
        }
    }
}

impl fmt::Debug for SmtpConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SmtpConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("use_tls", &self.use_tls)
            .field("has_credentials", &self.username.is_some())
            .finish_non_exhaustive()
    }
}

/// SMTP email client.
#[derive(Clone, Debug)]
pub struct SmtpClient {
    config: SmtpConfig,
}

impl SmtpClient {
    /// Creates an SMTP client.
    #[must_use]
    pub fn new(config: SmtpConfig) -> Self {
        Self { config }
    }

    fn build_message(&self, message: &EmailMessage) -> Result<Message> {
        if message.from.trim().is_empty() || message.to.is_empty() {
            return Err(Error::InvalidInput(
                "SMTP from and to addresses are required".to_string(),
            ));
        }
        let from: Mailbox = message
            .from
            .parse()
            .map_err(|_| Error::InvalidInput("SMTP from address is invalid".to_string()))?;
        let mut builder = Message::builder()
            .from(from)
            .subject(message.subject.clone());
        for to in &message.to {
            builder = builder.to(to
                .parse::<Mailbox>()
                .map_err(|_| Error::InvalidInput("SMTP to address is invalid".to_string()))?);
        }
        for cc in &message.cc {
            builder = builder.cc(cc
                .parse::<Mailbox>()
                .map_err(|_| Error::InvalidInput("SMTP cc address is invalid".to_string()))?);
        }
        for bcc in &message.bcc {
            builder = builder.bcc(
                bcc.parse::<Mailbox>()
                    .map_err(|_| Error::InvalidInput("SMTP bcc address is invalid".to_string()))?,
            );
        }
        if let Some(reply_to) = &message.reply_to {
            builder = builder.reply_to(reply_to.parse::<Mailbox>().map_err(|_| {
                Error::InvalidInput("SMTP reply-to address is invalid".to_string())
            })?);
        }
        let text = message.text.clone().unwrap_or_default();
        let email = if let Some(html) = message
            .html
            .clone()
            .filter(|value| !value.trim().is_empty())
        {
            builder.multipart(
                MultiPart::alternative()
                    .singlepart(
                        SinglePart::builder()
                            .header(lettre::message::header::ContentType::TEXT_PLAIN)
                            .body(if text.is_empty() {
                                strip_html_tags(&html)
                            } else {
                                text
                            }),
                    )
                    .singlepart(
                        SinglePart::builder()
                            .header(lettre::message::header::ContentType::TEXT_HTML)
                            .body(html),
                    ),
            )
        } else {
            builder.body(text)
        }
        .map_err(|error| Error::InvalidInput(error.to_string()))?;
        Ok(email)
    }

    fn mailer(&self) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
        let mut builder = if self.config.implicit_tls {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&self.config.host)
                .map_err(|error| Error::Config(error.to_string()))?
        } else if self.config.use_tls {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&self.config.host)
                .map_err(|error| Error::Config(error.to_string()))?
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&self.config.host)
        }
        .port(self.config.port);
        if let (Some(username), Some(password)) = (&self.config.username, &self.config.password) {
            builder = builder.credentials(Credentials::new(username.clone(), password.clone()));
        }
        Ok(builder.build())
    }

    /// Verifies the configured SMTP connection.
    ///
    /// # Errors
    ///
    /// Returns a configuration or delivery error.
    pub async fn verify_connection(&self) -> Result<()> {
        let mailer = self.mailer()?;
        mailer
            .test_connection()
            .await
            .map_err(|error| Error::provider("SMTP_CONNECTION_ERROR", error.to_string(), None))?;
        Ok(())
    }

    /// Sends one email with bounded retries for retryable SMTP errors.
    ///
    /// # Errors
    ///
    /// Returns validation, configuration, or delivery errors.
    pub async fn send_email_message(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        let email = self.build_message(message)?;
        let mailer = self.mailer()?;
        let max_attempts = self.config.max_send_retries.max(1);
        let mut last_error = String::new();
        for attempt in 0..max_attempts {
            match mailer.send(email.clone()).await {
                Ok(_) => {
                    return Ok(MessageSendResult {
                        message_id: None,
                        accepted: true,
                        accepted_count: message.to.len() as u32,
                    });
                }
                Err(error) => {
                    last_error = error.to_string();
                    if !is_retryable_smtp_error(&last_error) || attempt + 1 >= max_attempts {
                        return Err(Error::provider("SMTP_DELIVERY_ERROR", last_error, None));
                    }
                    sleep(Duration::from_millis(250 * u64::from(attempt + 1))).await;
                }
            }
        }
        Err(Error::provider("SMTP_DELIVERY_ERROR", last_error, None))
    }
}

#[async_trait]
impl EmailSender for SmtpClient {
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult> {
        self.send_email_message(message).await
    }
}

fn is_retryable_smtp_error(message: &str) -> bool {
    let normalized = message.to_ascii_lowercase();
    [
        "temporary",
        "timeout",
        "timed out",
        "connection reset",
        "connection refused",
        "try again",
        "421",
        "450",
        "451",
        "452",
    ]
    .iter()
    .any(|needle| normalized.contains(needle))
}

fn strip_html_tags(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut in_tag = false;
    for ch in value.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(ch),
            _ => {}
        }
    }
    output
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn rejects_missing_recipients() {
        let client = SmtpClient::new(SmtpConfig::default());
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: Vec::new(),
            subject: "Hi".into(),
            text: Some("Body".into()),
            ..EmailMessage::default()
        };
        assert!(client.build_message(&message).is_err());
    }

    #[test]
    fn builds_plaintext_message() {
        let client = SmtpClient::new(SmtpConfig {
            from_email: "a@example.com".into(),
            ..SmtpConfig::default()
        });
        let message = EmailMessage {
            from: "a@example.com".into(),
            to: vec!["b@example.com".into()],
            subject: "Hi".into(),
            text: Some("Body".into()),
            ..EmailMessage::default()
        };
        assert!(client.build_message(&message).is_ok());
    }
}

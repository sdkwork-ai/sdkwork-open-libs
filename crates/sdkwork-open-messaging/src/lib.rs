//! Provider-neutral email, SMS, and push messaging capability contracts.

#![warn(missing_docs)]

/// Built-in messaging provider default configurations.
pub mod providers;

use std::collections::BTreeMap;

use async_trait::async_trait;
use sdkwork_open_core::Result;
use serde::{Deserialize, Serialize};

/// An outbound email message.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailMessage {
    /// Sender address.
    pub from: String,
    /// Primary recipient addresses.
    pub to: Vec<String>,
    /// Carbon-copy recipients.
    pub cc: Vec<String>,
    /// Blind carbon-copy recipients.
    pub bcc: Vec<String>,
    /// Reply-to address.
    pub reply_to: Option<String>,
    /// Subject line.
    pub subject: String,
    /// Plain-text body.
    pub text: Option<String>,
    /// HTML body.
    pub html: Option<String>,
    /// Optional provider template id.
    pub template_id: Option<String>,
    /// Template variables.
    pub template_data: BTreeMap<String, String>,
}

/// An outbound SMS message.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmsMessage {
    /// Destination phone numbers in E.164 or provider-accepted form.
    pub phone_numbers: Vec<String>,
    /// Provider template code.
    pub template_code: Option<String>,
    /// Template parameters.
    pub template_params: BTreeMap<String, String>,
    /// SMS signature / sender id.
    pub sign_name: Option<String>,
    /// Plain message content when the provider supports it.
    pub content: Option<String>,
}

/// Normalized delivery result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageSendResult {
    /// Provider message / request id.
    pub message_id: Option<String>,
    /// Whether the provider accepted the message.
    pub accepted: bool,
    /// Number of accepted recipients.
    pub accepted_count: u32,
}

/// Provider-neutral email sender.
#[async_trait]
pub trait EmailSender: Send + Sync {
    /// Sends one email message.
    async fn send_email(&self, message: &EmailMessage) -> Result<MessageSendResult>;
}

/// Provider-neutral SMS sender.
#[async_trait]
pub trait SmsSender: Send + Sync {
    /// Sends one SMS message.
    async fn send_sms(&self, message: &SmsMessage) -> Result<MessageSendResult>;
}

//! Encrypted callback handling for the third-party platform verification ticket.

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::crypto::MessageCrypto;
use sdkwork_wechat_protocol::xml::parse_flat_xml;
use sdkwork_wechat_protocol::{Error, Result};

/// Parsed `component_verify_ticket` push message.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerifyTicketMessage {
    /// Third-party platform app id.
    #[serde(default)]
    pub app_id: String,
    /// Push timestamp (Unix seconds).
    #[serde(default)]
    pub create_time: i64,
    /// Message type, normally `component_verify_ticket`.
    #[serde(default)]
    pub info_type: String,
    /// The verification ticket used to obtain a component access token.
    #[serde(default)]
    pub component_verify_ticket: String,
}

impl VerifyTicketMessage {
    /// Returns true when this message is a verification-ticket push.
    #[must_use]
    pub fn is_verify_ticket(&self) -> bool {
        self.info_type == "component_verify_ticket"
    }
}

/// Verifies and decrypts third-party platform callback payloads.
#[derive(Debug)]
pub struct ComponentCallbackCrypto {
    crypto: MessageCrypto,
}

impl ComponentCallbackCrypto {
    /// Creates a callback codec from the callback token, EncodingAESKey, and component app id.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the AES key is invalid.
    pub fn new(
        token: impl Into<String>,
        encoding_aes_key: &str,
        component_app_id: impl Into<String>,
    ) -> Result<Self> {
        Ok(Self {
            crypto: MessageCrypto::new(token, encoding_aes_key, component_app_id)?,
        })
    }

    /// Computes the plain callback signature over `[token, timestamp, nonce]`.
    #[must_use]
    pub fn signature(&self, timestamp: &str, nonce: &str) -> String {
        self.crypto.signature(timestamp, nonce)
    }

    /// Verifies the plain callback signature.
    #[must_use]
    pub fn verify_signature(&self, signature: &str, timestamp: &str, nonce: &str) -> bool {
        self.crypto.verify_signature(signature, timestamp, nonce)
    }

    /// Verifies `msg_signature` and decrypts the `Encrypt` value.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] when the signature does not match and [`Error::Crypto`] or
    /// [`Error::Base64`] when decryption fails.
    pub fn decrypt_and_verify(
        &self,
        msg_signature: &str,
        timestamp: &str,
        nonce: &str,
        encrypt: &str,
    ) -> Result<String> {
        if !self
            .crypto
            .verify_message_signature(msg_signature, timestamp, nonce, encrypt)
        {
            return Err(Error::Signature);
        }
        self.crypto.decrypt(encrypt)
    }

    /// Verifies and decrypts a ticket push, then parses the XML body.
    ///
    /// # Errors
    ///
    /// Returns signature or crypto errors, or [`Error::InvalidResponse`] for malformed XML or
    /// missing required fields.
    pub fn parse_verify_ticket(
        &self,
        msg_signature: &str,
        timestamp: &str,
        nonce: &str,
        encrypt: &str,
    ) -> Result<VerifyTicketMessage> {
        let xml = self.decrypt_and_verify(msg_signature, timestamp, nonce, encrypt)?;
        Self::parse_xml(&xml)
    }

    /// Verifies a plain-text push signature and parses its XML body.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] for a bad signature or [`Error::InvalidResponse`] for
    /// malformed XML or missing fields.
    pub fn parse_verify_ticket_plain(
        &self,
        signature: &str,
        timestamp: &str,
        nonce: &str,
        xml: &str,
    ) -> Result<VerifyTicketMessage> {
        if !self.verify_signature(signature, timestamp, nonce) {
            return Err(Error::Signature);
        }
        Self::parse_xml(xml)
    }

    /// Parses a decrypted verification-ticket XML document.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidResponse`] for malformed XML or missing required fields.
    pub fn parse_xml(xml: &str) -> Result<VerifyTicketMessage> {
        let fields = parse_flat_xml(xml)?;
        let required = |name: &str| -> Result<String> {
            fields
                .get(name)
                .cloned()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| Error::InvalidResponse(format!("missing XML field {name}")))
        };
        let create_time = fields
            .get("CreateTime")
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(0);
        Ok(VerifyTicketMessage {
            app_id: required("AppId")?,
            create_time,
            info_type: required("InfoType")?,
            component_verify_ticket: required("ComponentVerifyTicket")?,
        })
    }

    /// Encrypts a plaintext callback body (used for tests and callback simulation).
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when encryption fails.
    pub fn encrypt(&self, plaintext: &str) -> Result<String> {
        self.crypto.encrypt(plaintext)
    }

    /// Computes the encrypted-message signature for `encrypt`.
    #[must_use]
    pub fn message_signature(&self, timestamp: &str, nonce: &str, encrypt: &str) -> String {
        self.crypto.message_signature(timestamp, nonce, encrypt)
    }
}

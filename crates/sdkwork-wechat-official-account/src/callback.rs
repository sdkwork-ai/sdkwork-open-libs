//! Official account callback signature verification, AES decryption, and XML parsing.

use sdkwork_wechat_protocol::crypto::MessageCrypto;
use sdkwork_wechat_protocol::xml::parse_flat_xml;
use sdkwork_wechat_protocol::{Error, Result};

/// Parsed inbound official account message or event.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InboundMessage {
    /// Developer original id (recipient account).
    pub to_user_name: String,
    /// Sender openid.
    pub from_user_name: String,
    /// Creation timestamp (Unix seconds).
    pub create_time: i64,
    /// Message type (`text`, `image`, `event`, etc.).
    pub msg_type: String,
    /// Event type for `event` messages.
    pub event: Option<String>,
    /// Event key.
    pub event_key: Option<String>,
    /// Text content.
    pub content: Option<String>,
    /// Message id.
    pub msg_id: Option<i64>,
    /// Media id.
    pub media_id: Option<String>,
    /// Media format.
    pub format: Option<String>,
    /// Voice recognition result.
    pub recognition: Option<String>,
    /// Image URL.
    pub pic_url: Option<String>,
    /// Location latitude.
    pub location_x: Option<f64>,
    /// Location longitude.
    pub location_y: Option<f64>,
    /// Map scale.
    pub scale: Option<i64>,
    /// Location label.
    pub label: Option<String>,
    /// Title.
    pub title: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// URL.
    pub url: Option<String>,
    /// Music URL.
    pub music_url: Option<String>,
    /// HD music URL.
    pub hq_music_url: Option<String>,
    /// Thumbnail media id.
    pub thumb_media_id: Option<String>,
    /// Event ticket (for QR scan events).
    pub ticket: Option<String>,
    /// Event latitude (for location events).
    pub latitude: Option<f64>,
    /// Event longitude (for location events).
    pub longitude: Option<f64>,
    /// Event precision.
    pub precision: Option<f64>,
}

impl InboundMessage {
    /// Returns true for a text message.
    #[must_use]
    pub fn is_text(&self) -> bool {
        self.msg_type == "text"
    }

    /// Returns true for an event message.
    #[must_use]
    pub fn is_event(&self) -> bool {
        self.msg_type == "event"
    }
}

/// Official account callback crypto helper.
#[derive(Debug)]
pub struct OfficialAccountCallback {
    crypto: MessageCrypto,
}

impl OfficialAccountCallback {
    /// Creates a callback helper from the callback token, EncodingAESKey, and app id.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the AES key is invalid.
    pub fn new(
        token: impl Into<String>,
        encoding_aes_key: &str,
        app_id: impl Into<String>,
    ) -> Result<Self> {
        Ok(Self {
            crypto: MessageCrypto::new(token, encoding_aes_key, app_id)?,
        })
    }

    /// Verifies the plain callback signature over `[token, timestamp, nonce]`.
    #[must_use]
    pub fn verify_signature(&self, signature: &str, timestamp: &str, nonce: &str) -> bool {
        self.crypto.verify_signature(signature, timestamp, nonce)
    }

    /// Verifies `msg_signature` and decrypts the `Encrypt` payload.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] for a bad signature and crypto/base64 errors for bad payloads.
    pub fn decrypt_message(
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

    /// Verifies and decrypts, then parses the inbound XML message.
    ///
    /// # Errors
    ///
    /// Returns signature/crypto errors or [`Error::InvalidResponse`] for malformed XML.
    pub fn parse_encrypted(
        &self,
        msg_signature: &str,
        timestamp: &str,
        nonce: &str,
        encrypt: &str,
    ) -> Result<InboundMessage> {
        let xml = self.decrypt_message(msg_signature, timestamp, nonce, encrypt)?;
        Self::parse_xml(&xml)
    }

    /// Verifies a plain-text signature and parses the inbound XML message.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] for a bad signature or [`Error::InvalidResponse`] for
    /// malformed XML.
    pub fn parse_plain(
        &self,
        signature: &str,
        timestamp: &str,
        nonce: &str,
        xml: &str,
    ) -> Result<InboundMessage> {
        if !self.verify_signature(signature, timestamp, nonce) {
            return Err(Error::Signature);
        }
        Self::parse_xml(xml)
    }

    /// Parses a decrypted inbound XML message.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidResponse`] for malformed XML or missing required fields.
    pub fn parse_xml(xml: &str) -> Result<InboundMessage> {
        let fields = parse_flat_xml(xml)?;
        let required = |name: &str| -> Result<String> {
            fields
                .get(name)
                .cloned()
                .ok_or_else(|| Error::InvalidResponse(format!("missing XML field {name}")))
        };
        let optional = |name: &str| -> Option<String> { fields.get(name).cloned() };
        let create_time = fields
            .get("CreateTime")
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(0);
        Ok(InboundMessage {
            to_user_name: required("ToUserName")?,
            from_user_name: required("FromUserName")?,
            create_time,
            msg_type: required("MsgType")?,
            event: optional("Event"),
            event_key: optional("EventKey"),
            content: optional("Content"),
            msg_id: fields
                .get("MsgId")
                .and_then(|value| value.parse::<i64>().ok()),
            media_id: optional("MediaId"),
            format: optional("Format"),
            recognition: optional("Recognition"),
            pic_url: optional("PicUrl"),
            location_x: fields
                .get("Location_X")
                .and_then(|value| value.parse::<f64>().ok()),
            location_y: fields
                .get("Location_Y")
                .and_then(|value| value.parse::<f64>().ok()),
            scale: fields
                .get("Scale")
                .and_then(|value| value.parse::<i64>().ok()),
            label: optional("Label"),
            title: optional("Title"),
            description: optional("Description"),
            url: optional("Url"),
            music_url: optional("MusicUrl"),
            hq_music_url: optional("HQMusicUrl"),
            thumb_media_id: optional("ThumbMediaId"),
            ticket: optional("Ticket"),
            latitude: fields
                .get("Latitude")
                .and_then(|value| value.parse::<f64>().ok()),
            longitude: fields
                .get("Longitude")
                .and_then(|value| value.parse::<f64>().ok()),
            precision: fields
                .get("Precision")
                .and_then(|value| value.parse::<f64>().ok()),
        })
    }

    /// Encrypts a reply body.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when encryption fails.
    pub fn encrypt_reply(&self, plaintext: &str) -> Result<String> {
        self.crypto.encrypt(plaintext)
    }

    /// Computes `msg_signature` for an encrypted reply.
    #[must_use]
    pub fn message_signature(&self, timestamp: &str, nonce: &str, encrypt: &str) -> String {
        self.crypto.message_signature(timestamp, nonce, encrypt)
    }

    /// Computes the plain signature.
    #[must_use]
    pub fn signature(&self, timestamp: &str, nonce: &str) -> String {
        self.crypto.signature(timestamp, nonce)
    }
}

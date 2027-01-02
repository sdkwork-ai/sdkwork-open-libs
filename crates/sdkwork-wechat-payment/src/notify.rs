//! WeChat Pay APIv3 notification verification and resource decryption.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::sign::PlatformVerifier;

/// Signature headers of a WeChat Pay callback.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationHeaders {
    /// `Wechatpay-Timestamp` value.
    pub timestamp: String,
    /// `Wechatpay-Nonce` value.
    pub nonce: String,
    /// `Wechatpay-Signature` value.
    pub signature: String,
    /// `Wechatpay-Serial` value.
    pub serial: String,
}

impl NotificationHeaders {
    /// Extracts the notification headers from a case-insensitive header list.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] when a required header is missing.
    pub fn from_pairs(pairs: &[(String, String)]) -> Result<Self> {
        let find = |name: &str| -> Option<String> {
            pairs
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.clone())
        };
        let required = |name: &str| -> Result<String> {
            find(name).ok_or_else(|| Error::Config(format!("missing header {name}")))
        };
        Ok(Self {
            timestamp: required("Wechatpay-Timestamp")?,
            nonce: required("Wechatpay-Nonce")?,
            signature: required("Wechatpay-Signature")?,
            serial: find("Wechatpay-Serial").unwrap_or_default(),
        })
    }

    /// Returns the APIv3 notification signature headers as name/value pairs.
    ///
    /// An empty serial is omitted, matching WeChat's legacy certificate-serial behavior.
    #[must_use]
    pub fn to_pairs(&self) -> Vec<(String, String)> {
        let mut headers = vec![
            ("Wechatpay-Timestamp".to_string(), self.timestamp.clone()),
            ("Wechatpay-Nonce".to_string(), self.nonce.clone()),
            ("Wechatpay-Signature".to_string(), self.signature.clone()),
        ];
        if !self.serial.is_empty() {
            headers.push(("Wechatpay-Serial".to_string(), self.serial.clone()));
        }
        headers
    }
}

/// Notification envelope.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NotificationEnvelope {
    /// Notification id.
    #[serde(default)]
    pub id: String,
    /// Creation time (RFC 3339).
    #[serde(default)]
    pub create_time: String,
    /// Event type, e.g. `TRANSACTION.SUCCESS` or `REFUND.SUCCESS`.
    #[serde(default)]
    pub event_type: String,
    /// Resource type, e.g. `encrypt-resource`.
    #[serde(default)]
    pub resource_type: String,
    /// Encrypted resource.
    #[serde(default)]
    pub resource: NotificationResource,
    /// Summary.
    #[serde(default)]
    pub summary: Option<String>,
}

/// Encrypted notification resource.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NotificationResource {
    /// Encryption algorithm (`AEAD_AES_256_GCM`).
    #[serde(default)]
    pub algorithm: String,
    /// Base64 ciphertext (includes GCM tag).
    #[serde(default)]
    pub ciphertext: String,
    /// Associated data (optional).
    #[serde(default)]
    pub associated_data: Option<String>,
    /// Nonce.
    #[serde(default)]
    pub nonce: String,
    /// Original resource type.
    #[serde(default)]
    pub original_type: Option<String>,
}

/// Decrypted resource with its original type.
#[derive(Clone, Debug)]
pub struct DecryptedResource<T> {
    /// Original resource type.
    pub original_type: Option<String>,
    /// Decrypted resource payload.
    pub data: T,
}

/// Builds the message covered by a WeChat Pay APIv3 callback notification signature.
#[must_use]
pub fn notification_sign_payload(timestamp: &str, nonce: &str, body: &str) -> String {
    format!("{timestamp}\n{nonce}\n{body}\n")
}

/// Verifies a callback signature and parses the notification envelope.
///
/// # Errors
///
/// Returns [`Error::Signature`] for an invalid signature or [`Error::Serialization`] for a
/// malformed body.
pub fn verify_notification(
    verifier: &PlatformVerifier,
    headers: &NotificationHeaders,
    body: &str,
) -> Result<NotificationEnvelope> {
    let message = notification_sign_payload(&headers.timestamp, &headers.nonce, body);
    verifier.verify(&message, &headers.signature)?;
    Ok(serde_json::from_str(body)?)
}

/// Decrypts an AES-256-GCM notification resource and deserializes it.
///
/// # Errors
///
/// Returns [`Error::Config`] for an invalid APIv3 key, [`Error::Crypto`] for decryption
/// failure, or [`Error::Serialization`] when the plaintext is not the requested JSON type.
/// Decrypts an AES-256-GCM notification resource and returns plaintext bytes.
///
/// # Errors
///
/// Returns [`Error::Config`] for an invalid APIv3 key, [`Error::Crypto`] for decryption
/// failure, or a base64 error for malformed ciphertext.
pub fn decrypt_notification_bytes(
    api_v3_key: &str,
    associated_data: Option<&str>,
    nonce: &str,
    ciphertext: &str,
) -> Result<Vec<u8>> {
    let key = api_v3_key.as_bytes();
    if key.len() != 32 {
        return Err(Error::Config(
            "APIv3 key must be exactly 32 bytes".to_string(),
        ));
    }
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| Error::Config("invalid AES-256-GCM APIv3 key".to_string()))?;
    let nonce_bytes = nonce.as_bytes();
    if nonce_bytes.len() != 12 {
        return Err(Error::Crypto(
            "notification nonce must be 12 bytes".to_string(),
        ));
    }
    let ciphertext = STANDARD.decode(ciphertext.as_bytes())?;
    let associated_data = associated_data.unwrap_or_default();
    cipher
        .decrypt(
            Nonce::from_slice(nonce_bytes),
            Payload {
                msg: &ciphertext,
                aad: associated_data.as_bytes(),
            },
        )
        .map_err(|_| Error::Crypto("notification resource decryption failed".to_string()))
}

/// Decrypts an AES-256-GCM notification resource and deserializes it.
///
/// # Errors
///
/// Returns [`Error::Config`] for an invalid APIv3 key, [`Error::Crypto`] for decryption
/// failure, or [`Error::Serialization`] when the plaintext is not the requested JSON type.
pub fn decrypt_notification_resource<T: DeserializeOwned>(
    api_v3_key: &str,
    resource: &NotificationResource,
) -> Result<DecryptedResource<T>> {
    let plaintext = decrypt_notification_bytes(
        api_v3_key,
        resource.associated_data.as_deref(),
        &resource.nonce,
        &resource.ciphertext,
    )?;
    let data = serde_json::from_slice(&plaintext)?;
    Ok(DecryptedResource {
        original_type: resource.original_type.clone(),
        data,
    })
}

/// Verifies and decrypts a notification in one step.
///
/// # Errors
///
/// Returns signature, decryption, configuration, or deserialization errors.
pub fn verify_and_decrypt_notification<T: DeserializeOwned>(
    verifier: &PlatformVerifier,
    api_v3_key: &str,
    headers: &NotificationHeaders,
    body: &str,
) -> Result<(NotificationEnvelope, DecryptedResource<T>)> {
    let envelope = verify_notification(verifier, headers, body)?;
    let resource = decrypt_notification_resource(api_v3_key, &envelope.resource)?;
    Ok((envelope, resource))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_notification_sign_payload_and_header_pairs() {
        assert_eq!(
            notification_sign_payload("1700000000", "nonce-1", "{}"),
            "1700000000\nnonce-1\n{}\n"
        );
        let headers = NotificationHeaders {
            timestamp: "1700000000".to_string(),
            nonce: "nonce-1".to_string(),
            signature: "SIG".to_string(),
            serial: "PUB_KEY_ID_1".to_string(),
        };
        let pairs = headers.to_pairs();
        assert_eq!(pairs.len(), 4);
        assert_eq!(pairs[0].0, "Wechatpay-Timestamp");
        assert_eq!(pairs[0].1, "1700000000");
        assert_eq!(pairs[1].0, "Wechatpay-Nonce");
        assert_eq!(pairs[2].0, "Wechatpay-Signature");
        assert_eq!(pairs[3].0, "Wechatpay-Serial");
        assert_eq!(pairs[3].1, "PUB_KEY_ID_1");
        let without_serial = NotificationHeaders {
            serial: String::new(),
            ..headers
        };
        assert_eq!(without_serial.to_pairs().len(), 3);
    }
}

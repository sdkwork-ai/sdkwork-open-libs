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
    let message = format!("{}\n{}\n{}\n", headers.timestamp, headers.nonce, body);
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

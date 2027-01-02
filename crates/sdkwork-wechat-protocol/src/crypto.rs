//! Signature verification and AES-CBC encryption used by WeChat callbacks and mini program data.

use aes::{Aes128, Aes256};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use cbc::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit, block_padding::Pkcs7};
use rand::RngCore;
use sha1::{Digest, Sha1};
use std::fmt;

use crate::error::{Error, Result};

type Aes256CbcDec = cbc::Decryptor<Aes256>;
type Aes256CbcEnc = cbc::Encryptor<Aes256>;
type Aes128CbcDec = cbc::Decryptor<Aes128>;

/// Returns the lowercase hex SHA-1 digest of `data`.
#[must_use]
pub fn sha1_hex(data: &[u8]) -> String {
    hex::encode(Sha1::digest(data))
}

/// Computes the WeChat `signature` / `msg_signature`: sort parts, concatenate, SHA-1.
#[must_use]
pub fn signature(parts: &[&str]) -> String {
    let mut sorted = parts.to_vec();
    sorted.sort_unstable();
    sha1_hex(sorted.concat().as_bytes())
}

/// Verifies a WeChat signature using a constant-shape comparison and ASCII-case folding.
#[must_use]
pub fn verify_signature(parts: &[&str], expected: &str) -> bool {
    constant_time_eq_ascii_case(&signature(parts), expected)
}

fn constant_time_eq_ascii_case(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (left, right) in left.iter().zip(right) {
        diff |= left.to_ascii_lowercase() ^ right.to_ascii_lowercase();
    }
    diff == 0
}

/// AES-CBC message codec for WeChat encrypted callbacks (official account / component platform).
///
/// The key is derived from a 43-character `EncodingAESKey`; the first 16 key bytes are the IV.
pub struct MessageCrypto {
    token: String,
    app_id: String,
    key: [u8; 32],
    iv: [u8; 16],
}

impl fmt::Debug for MessageCrypto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MessageCrypto")
            .field("app_id", &self.app_id)
            .finish_non_exhaustive()
    }
}

impl MessageCrypto {
    /// Creates a codec from the callback token, 43-character `EncodingAESKey`, and app id.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the AES key is not 43 characters or does not decode to 32 bytes.
    pub fn new(
        token: impl Into<String>,
        encoding_aes_key: &str,
        app_id: impl Into<String>,
    ) -> Result<Self> {
        if encoding_aes_key.chars().count() != 43 {
            return Err(Error::Crypto(
                "encoding AES key must be 43 characters".to_string(),
            ));
        }
        let decoded = STANDARD.decode(format!("{encoding_aes_key}="))?;
        let key: [u8; 32] = decoded
            .try_into()
            .map_err(|_| Error::Crypto("encoding AES key must decode to 32 bytes".to_string()))?;
        let mut iv = [0u8; 16];
        iv.copy_from_slice(&key[..16]);
        Ok(Self {
            token: token.into(),
            app_id: app_id.into(),
            key,
            iv,
        })
    }

    /// Computes a callback signature over `[token, timestamp, nonce]`.
    #[must_use]
    pub fn signature(&self, timestamp: &str, nonce: &str) -> String {
        signature(&[&self.token, timestamp, nonce])
    }

    /// Verifies a plain callback signature.
    #[must_use]
    pub fn verify_signature(&self, expected: &str, timestamp: &str, nonce: &str) -> bool {
        verify_signature(&[&self.token, timestamp, nonce], expected)
    }

    /// Computes an encrypted-message signature over `[token, timestamp, nonce, encrypt]`.
    #[must_use]
    pub fn message_signature(&self, timestamp: &str, nonce: &str, encrypt: &str) -> String {
        signature(&[&self.token, timestamp, nonce, encrypt])
    }

    /// Verifies an encrypted-message signature over `[token, timestamp, nonce, encrypt]`.
    #[must_use]
    pub fn verify_message_signature(
        &self,
        expected: &str,
        timestamp: &str,
        nonce: &str,
        encrypt: &str,
    ) -> bool {
        verify_signature(&[&self.token, timestamp, nonce, encrypt], expected)
    }

    /// Decrypts and validates a base64 `Encrypt` payload, returning the plaintext message.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] for malformed plaintext, a wrong app id, or invalid padding,
    /// and [`Error::Base64`] for an invalid payload.
    pub fn decrypt(&self, encrypt: &str) -> Result<String> {
        let decoded = STANDARD.decode(encrypt)?;
        let plaintext = decrypt_aes256_cbc(&self.key, &self.iv, &decoded)?;
        if plaintext.len() < 20 {
            return Err(Error::Crypto("decrypted message is too short".to_string()));
        }
        let msg_len =
            u32::from_be_bytes([plaintext[16], plaintext[17], plaintext[18], plaintext[19]])
                as usize;
        let message_end = 20usize
            .checked_add(msg_len)
            .filter(|end| *end <= plaintext.len())
            .ok_or_else(|| Error::Crypto("decrypted message length is invalid".to_string()))?;
        let message = &plaintext[20..message_end];
        let received_app_id = &plaintext[message_end..];
        if received_app_id != self.app_id.as_bytes() {
            return Err(Error::Crypto(
                "decrypted message app id does not match".to_string(),
            ));
        }
        String::from_utf8(message.to_vec())
            .map_err(|_| Error::Crypto("decrypted message is not UTF-8".to_string()))
    }

    /// Encrypts `plaintext` using a fresh random 16-byte prefix.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] if encryption fails.
    pub fn encrypt(&self, plaintext: &str) -> Result<String> {
        let mut random = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut random);
        self.encrypt_with_random(plaintext, random)
    }

    /// Encrypts `plaintext` with a caller-provided 16-byte random prefix (for deterministic tests).
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] if encryption fails.
    pub fn encrypt_with_random(&self, plaintext: &str, random: [u8; 16]) -> Result<String> {
        let message = plaintext.as_bytes();
        let message_len = u32::try_from(message.len())
            .map_err(|_| Error::Crypto("message is too large".to_string()))?;
        let mut raw = Vec::with_capacity(16 + 4 + message.len() + self.app_id.len());
        raw.extend_from_slice(&random);
        raw.extend_from_slice(&message_len.to_be_bytes());
        raw.extend_from_slice(message);
        raw.extend_from_slice(self.app_id.as_bytes());
        let encrypted = encrypt_aes256_cbc(&self.key, &self.iv, &raw)?;
        Ok(STANDARD.encode(encrypted))
    }
}

/// A decrypted WeChat safe-mode callback envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncryptedEnvelope {
    /// Inner message payload bytes.
    pub message: Vec<u8>,
    /// Trailing receive id (the official-account appid, or component appid).
    pub receive_id: String,
}

/// Errors from decoding a WeChat encrypted-callback envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnvelopeDecodeError {
    /// The EncodingAESKey is not valid 43-character base64 for 32 bytes.
    InvalidEncodingAesKey(String),
    /// The encrypted payload is not valid base64.
    InvalidEncoding,
    /// AES-CBC decryption or PKCS#7 padding validation failed.
    Decrypt,
    /// The decrypted frame is structurally invalid.
    MalformedPayload(String),
    /// The encrypted payload or declared message length exceeded the caller's bound.
    PayloadTooLarge,
}

impl fmt::Display for EnvelopeDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEncodingAesKey(detail) => {
                write!(formatter, "invalid EncodingAESKey: {detail}")
            }
            Self::InvalidEncoding => write!(formatter, "invalid base64 encoding"),
            Self::Decrypt => write!(
                formatter,
                "AES-CBC decryption or PKCS#7 padding validation failed"
            ),
            Self::MalformedPayload(detail) => {
                write!(formatter, "malformed encrypted envelope: {detail}")
            }
            Self::PayloadTooLarge => {
                write!(
                    formatter,
                    "encrypted payload exceeds the configured size limit"
                )
            }
        }
    }
}

impl std::error::Error for EnvelopeDecodeError {}

/// Decodes and decrypts a WeChat safe-mode encrypted callback envelope.
///
/// The frame is `random(16) || message_len(4, big-endian) || message || receive_id`,
/// encrypted with AES-256-CBC and PKCS#7 padding using the key derived from a
/// 43-character `EncodingAESKey` (whose first 16 bytes are the IV). `max_encrypted_chars`
/// bounds the base64 input and `max_message_bytes` bounds the declared message length;
/// callers keep their own policy limits. The receive id is returned without validating it
/// against an app id so callers can match it against their own account lookup.
///
/// # Errors
///
/// Returns [`EnvelopeDecodeError`] for an invalid key, base64 payload, ciphertext shape,
/// padding, declared length, or structural envelope violation.
pub fn decode_encrypted_envelope(
    encoding_aes_key: &str,
    encrypt: &str,
    max_encrypted_chars: usize,
    max_message_bytes: usize,
) -> std::result::Result<EncryptedEnvelope, EnvelopeDecodeError> {
    let key = decode_envelope_aes_key(encoding_aes_key)?;
    if encrypt.is_empty() || encrypt.len() > max_encrypted_chars {
        return Err(EnvelopeDecodeError::PayloadTooLarge);
    }
    let mut ciphertext = STANDARD
        .decode(encrypt)
        .map_err(|_| EnvelopeDecodeError::InvalidEncoding)?;
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return Err(EnvelopeDecodeError::MalformedPayload(
            "ciphertext is not a multiple of the AES block size".to_string(),
        ));
    }
    let mut iv = [0u8; 16];
    iv.copy_from_slice(&key[..16]);
    let plain = Aes256CbcDec::new_from_slices(&key, &iv)
        .map_err(|_| {
            EnvelopeDecodeError::InvalidEncodingAesKey("bad key or iv length".to_string())
        })?
        .decrypt_padded_mut::<Pkcs7>(&mut ciphertext)
        .map_err(|_| EnvelopeDecodeError::Decrypt)?;
    if plain.len() < 20 {
        return Err(EnvelopeDecodeError::MalformedPayload(
            "decrypted payload is shorter than the WeChat envelope".to_string(),
        ));
    }
    let message_len = u32::from_be_bytes([plain[16], plain[17], plain[18], plain[19]]) as usize;
    let Some(message_end) = 20usize.checked_add(message_len) else {
        return Err(EnvelopeDecodeError::PayloadTooLarge);
    };
    if message_len > max_message_bytes || message_end > plain.len() {
        return Err(EnvelopeDecodeError::PayloadTooLarge);
    }
    Ok(EncryptedEnvelope {
        message: plain[20..message_end].to_vec(),
        receive_id: String::from_utf8_lossy(&plain[message_end..])
            .trim_end_matches(char::from(0))
            .to_string(),
    })
}

fn decode_envelope_aes_key(
    encoding_aes_key: &str,
) -> std::result::Result<[u8; 32], EnvelopeDecodeError> {
    let trimmed = encoding_aes_key.trim();
    let padded = match trimmed.chars().count() {
        43 => format!("{trimmed}="),
        44 => trimmed.to_string(),
        _ => {
            return Err(EnvelopeDecodeError::InvalidEncodingAesKey(
                "EncodingAESKey must be 43 base64 characters".to_string(),
            ));
        }
    };
    let decoded = STANDARD.decode(padded.as_bytes()).map_err(|_| {
        EnvelopeDecodeError::InvalidEncodingAesKey("key is not valid base64".to_string())
    })?;
    decoded.try_into().map_err(|_| {
        EnvelopeDecodeError::InvalidEncodingAesKey("key must decode to 32 bytes".to_string())
    })
}

/// Decrypts mini program `encryptedData` using the base64 `session_key` and `iv`.
///
/// # Errors
///
/// Returns [`Error::Crypto`] for invalid key/IV length or padding and [`Error::Base64`] for
/// malformed inputs.
pub fn decrypt_miniprogram_data(
    session_key: &str,
    encrypted_data: &str,
    iv: &str,
) -> Result<String> {
    let key_bytes = STANDARD.decode(session_key)?;
    let key: [u8; 16] = key_bytes
        .try_into()
        .map_err(|_| Error::Crypto("session_key must decode to 16 bytes".to_string()))?;
    let iv_bytes = STANDARD.decode(iv)?;
    let iv: [u8; 16] = iv_bytes
        .try_into()
        .map_err(|_| Error::Crypto("iv must decode to 16 bytes".to_string()))?;
    let data = STANDARD.decode(encrypted_data)?;
    let plaintext = decrypt_aes128_cbc(&key, &iv, &data)?;
    String::from_utf8(plaintext)
        .map_err(|_| Error::Crypto("decrypted data is not UTF-8".to_string()))
}

fn decrypt_aes256_cbc(key: &[u8; 32], iv: &[u8; 16], data: &[u8]) -> Result<Vec<u8>> {
    let mut buffer = data.to_vec();
    let plaintext = Aes256CbcDec::new(&(*key).into(), &(*iv).into())
        .decrypt_padded_mut::<Pkcs7>(&mut buffer)
        .map_err(|_| Error::Crypto("AES-256-CBC decryption failed".to_string()))?;
    Ok(plaintext.to_vec())
}

fn encrypt_aes256_cbc(key: &[u8; 32], iv: &[u8; 16], data: &[u8]) -> Result<Vec<u8>> {
    let mut buffer = data.to_vec();
    let message_len = buffer.len();
    let block_count = message_len
        .checked_div(16)
        .and_then(|blocks| blocks.checked_add(1))
        .and_then(|blocks| blocks.checked_mul(16))
        .ok_or_else(|| Error::Crypto("message is too large".to_string()))?;
    buffer.resize(block_count, 0);
    let ciphertext = Aes256CbcEnc::new(&(*key).into(), &(*iv).into())
        .encrypt_padded_mut::<Pkcs7>(&mut buffer, message_len)
        .map_err(|_| Error::Crypto("AES-256-CBC encryption failed".to_string()))?;
    Ok(ciphertext.to_vec())
}

fn decrypt_aes128_cbc(key: &[u8; 16], iv: &[u8; 16], data: &[u8]) -> Result<Vec<u8>> {
    let mut buffer = data.to_vec();
    let plaintext = Aes128CbcDec::new(&(*key).into(), &(*iv).into())
        .decrypt_padded_mut::<Pkcs7>(&mut buffer)
        .map_err(|_| Error::Crypto("AES-128-CBC decryption failed".to_string()))?;
    Ok(plaintext.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENCODING_AES_KEY: &str = "AwoRGB8mLTQ7QklQV15lbHN6gYiPlp2kq7K5wMfO1dw";

    #[test]
    fn sorts_parts_for_signature() {
        let value = signature(&["token", "1400000000", "nonce"]);
        assert_eq!(value, "2a738543c62ee0c24c40516202bcf5ba4279885a");
    }

    #[test]
    fn message_signature_includes_encrypt() {
        let value = signature(&["token", "1400000000", "nonce", "encrypt"]);
        assert_eq!(value, "51a7913b87904da97d84700cd108cf7c681536fe");
    }

    #[test]
    fn encrypted_message_round_trips() -> Result<()> {
        let crypto = MessageCrypto::new("token", ENCODING_AES_KEY, "wx_demo")?;
        let encrypted = crypto.encrypt_with_random("<xml>你好</xml>", [7u8; 16])?;
        assert_eq!(crypto.decrypt(&encrypted)?, "<xml>你好</xml>");
        assert!(crypto.verify_message_signature(
            &signature(&["token", "1", "n", &encrypted]),
            "1",
            "n",
            &encrypted
        ));
        Ok(())
    }

    #[test]
    fn rejects_message_for_another_app() -> Result<()> {
        let sender = MessageCrypto::new("token", ENCODING_AES_KEY, "wx_sender")?;
        let receiver = MessageCrypto::new("token", ENCODING_AES_KEY, "wx_receiver")?;
        let encrypted = sender.encrypt_with_random("hello", [3u8; 16])?;
        assert!(matches!(
            receiver.decrypt(&encrypted),
            Err(Error::Crypto(_))
        ));
        Ok(())
    }

    #[test]
    fn rejects_invalid_aes_key_length() {
        assert!(matches!(
            MessageCrypto::new("token", "short", "wx_demo"),
            Err(Error::Crypto(_))
        ));
    }

    #[test]
    fn verifies_signature_case_insensitively_and_rejects_mismatch() {
        let expected = signature(&["token", "1400000000", "nonce"]);
        assert!(verify_signature(
            &["token", "1400000000", "nonce"],
            &expected.to_uppercase()
        ));
        assert!(!verify_signature(
            &["token", "1400000000", "nonce"],
            &expected[..expected.len() - 1]
        ));
    }

    #[test]
    fn decodes_bounded_envelope_and_rejects_invalid_inputs()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let crypto = MessageCrypto::new("token", ENCODING_AES_KEY, "wx_receive")?;
        let encrypted = crypto.encrypt_with_random("hello", [5u8; 16])?;
        let envelope = decode_encrypted_envelope(ENCODING_AES_KEY, &encrypted, 4096, 4096)?;
        assert_eq!(envelope.message, b"hello");
        assert_eq!(envelope.receive_id, "wx_receive");

        assert!(matches!(
            decode_encrypted_envelope(ENCODING_AES_KEY, &encrypted, 4096, 1),
            Err(EnvelopeDecodeError::PayloadTooLarge)
        ));
        assert!(matches!(
            decode_encrypted_envelope(ENCODING_AES_KEY, &encrypted, 1, 4096),
            Err(EnvelopeDecodeError::PayloadTooLarge)
        ));
        assert!(matches!(
            decode_encrypted_envelope("short", &encrypted, 4096, 4096),
            Err(EnvelopeDecodeError::InvalidEncodingAesKey(_))
        ));
        assert!(matches!(
            decode_encrypted_envelope(ENCODING_AES_KEY, "not-base64!!", 4096, 4096),
            Err(EnvelopeDecodeError::InvalidEncoding)
        ));
        assert!(matches!(
            decode_encrypted_envelope(ENCODING_AES_KEY, "AAAA", 4096, 4096),
            Err(EnvelopeDecodeError::MalformedPayload(_))
        ));
        Ok(())
    }
}

//! Standards-based Web Push client.
//!
//! Implements RFC 8030 delivery, RFC 8292 VAPID authentication (ES256), and
//! RFC 8291 message encryption (`aes128gcm`). A device token for this provider
//! is the JSON serialization of a browser `PushSubscription` object:
//! `{"endpoint":"https://...","keys":{"p256dh":"...","auth":"..."}}`.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes128Gcm, Nonce};
use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::{PublicKey, SecretKey};
use rand::rngs::OsRng;
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushPriority, PushProvider, PushSendRequest};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Sha256;
use url::Url;

/// Stable provider code for Web Push.
pub const WEB_PUSH_PROVIDER_CODE: &str = "web_push";
/// Maximum plaintext record size advertised in the aes128gcm header.
const RECORD_SIZE: usize = 4096;
/// Default TTL used when the notification does not specify one.
const DEFAULT_TTL_SECONDS: u32 = 86_400;
/// VAPID token lifetime (12 hours).
const VAPID_TTL_SECONDS: u64 = 43_200;

/// Browser push subscription keys.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WebPushKeys {
    /// P-256 ECDH public key (base64url, uncompressed point).
    pub p256dh: String,
    /// 16-byte authentication secret (base64url).
    pub auth: String,
}

/// Browser `PushSubscription` encoded in a device token.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WebPushSubscription {
    /// Push service endpoint URL.
    pub endpoint: String,
    /// Encryption keys.
    pub keys: WebPushKeys,
}

/// Web Push client configuration.
#[derive(Clone)]
pub struct WebPushConfig {
    /// VAPID contact subject (`mailto:` or `https://`).
    pub subject: String,
    /// VAPID public key (base64url uncompressed P-256 point).
    pub public_key: String,
    /// VAPID private key (base64url 32-byte P-256 scalar).
    pub private_key: String,
}

impl fmt::Debug for WebPushConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WebPushConfig")
            .field("subject", &self.subject)
            .field("public_key", &self.public_key)
            .field("has_private_key", &!self.private_key.is_empty())
            .finish()
    }
}

/// Web Push provider client.
pub struct WebPushClient {
    config: WebPushConfig,
    secret_key: SecretKey,
    public_key_b64: String,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for WebPushClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WebPushClient")
            .field("subject", &self.config.subject)
            .field("public_key", &self.public_key_b64)
            .finish_non_exhaustive()
    }
}

impl WebPushClient {
    /// Creates a Web Push client from VAPID keys.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] or [`Error::Crypto`] when the VAPID keys are
    /// missing, invalid, or do not match.
    pub fn new(config: WebPushConfig, transport: Arc<dyn HttpTransport>) -> Result<Self> {
        if config.subject.trim().is_empty() {
            return Err(Error::Config(
                "Web Push VAPID subject is required".to_string(),
            ));
        }
        let private_bytes = URL_SAFE_NO_PAD
            .decode(config.private_key.trim())
            .map_err(|error| Error::Crypto(format!("invalid VAPID private key: {error}")))?;
        let secret_key = SecretKey::from_slice(&private_bytes)
            .map_err(|error| Error::Crypto(format!("invalid VAPID private key: {error}")))?;
        let derived_public = secret_key.public_key().to_encoded_point(false);
        let derived_b64 = URL_SAFE_NO_PAD.encode(derived_public.as_bytes());
        let configured = config.public_key.trim();
        if !configured.is_empty() && configured != derived_b64 {
            return Err(Error::Config(
                "VAPID public key does not match the private key".to_string(),
            ));
        }
        Ok(Self {
            config,
            secret_key,
            public_key_b64: derived_b64,
            transport,
        })
    }

    /// Generates a fresh VAPID key pair (base64url public/private keys).
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] if the operating system RNG is unavailable.
    pub fn generate_vapid_keys() -> Result<(String, String)> {
        let secret = SecretKey::random(&mut OsRng);
        let public = secret.public_key().to_encoded_point(false);
        Ok((
            URL_SAFE_NO_PAD.encode(public.as_bytes()),
            URL_SAFE_NO_PAD.encode(secret.to_bytes()),
        ))
    }

    fn vapid_authorization(&self, endpoint: &str) -> Result<String> {
        let url = Url::parse(endpoint)?;
        let origin = url.origin().ascii_serialization();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Crypto(error.to_string()))?
            .as_secs();
        let header =
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&json!({"alg": "ES256", "typ": "JWT"}))?);
        let claims = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&json!({
            "aud": origin,
            "exp": now.saturating_add(VAPID_TTL_SECONDS),
            "sub": self.config.subject,
        }))?);
        let signing_input = format!("{header}.{claims}");
        let key = SigningKey::from(self.secret_key.clone());
        let signature: Signature = key.sign(signing_input.as_bytes());
        let jwt = format!(
            "{signing_input}.{}",
            URL_SAFE_NO_PAD.encode(signature.to_bytes())
        );
        Ok(format!("vapid t={jwt}, k={}", self.public_key_b64))
    }

    fn parse_subscription(token: &str) -> Result<WebPushSubscription> {
        let subscription: WebPushSubscription = serde_json::from_str(token).map_err(|error| {
            Error::InvalidInput(format!("invalid Web Push subscription JSON: {error}"))
        })?;
        let endpoint = Url::parse(&subscription.endpoint)
            .map_err(|error| Error::InvalidInput(format!("invalid Web Push endpoint: {error}")))?;
        let local = matches!(endpoint.host_str(), Some("localhost" | "127.0.0.1" | "::1"));
        if endpoint.scheme() != "https" && !(endpoint.scheme() == "http" && local) {
            return Err(Error::InvalidInput(
                "Web Push endpoint must use HTTPS".to_string(),
            ));
        }
        Ok(subscription)
    }

    fn encrypt_payload(subscription: &WebPushSubscription, plaintext: &[u8]) -> Result<Vec<u8>> {
        let ephemeral = SecretKey::random(&mut OsRng);
        Self::encrypt_payload_with_key(subscription, plaintext, &ephemeral)
    }

    fn encrypt_payload_with_key(
        subscription: &WebPushSubscription,
        plaintext: &[u8],
        ephemeral: &SecretKey,
    ) -> Result<Vec<u8>> {
        let ua_bytes = URL_SAFE_NO_PAD
            .decode(subscription.keys.p256dh.trim())
            .map_err(|error| Error::Crypto(format!("invalid p256dh key: {error}")))?;
        let ua_public = PublicKey::from_sec1_bytes(&ua_bytes)
            .map_err(|error| Error::Crypto(format!("invalid p256dh key: {error}")))?;
        let auth_secret = URL_SAFE_NO_PAD
            .decode(subscription.keys.auth.trim())
            .map_err(|error| Error::Crypto(format!("invalid auth secret: {error}")))?;
        if auth_secret.len() != 16 {
            return Err(Error::Crypto(
                "Web Push auth secret must be 16 bytes".to_string(),
            ));
        }
        let as_public = ephemeral.public_key().to_encoded_point(false);
        let as_bytes = as_public.as_bytes();
        let shared =
            p256::ecdh::diffie_hellman(ephemeral.to_nonzero_scalar(), ua_public.as_affine());
        let ecdh_secret = shared.raw_secret_bytes();

        // RFC 8291 section 3.4 key derivation.
        let mut prk_hmac = <Hmac<Sha256> as Mac>::new_from_slice(&auth_secret)
            .map_err(|_| Error::Crypto("invalid auth secret".to_string()))?;
        prk_hmac.update(&ecdh_secret);
        let prk_key = prk_hmac.finalize().into_bytes();
        let mut info = Vec::with_capacity(19 + ua_bytes.len() + as_bytes.len());
        info.extend_from_slice(b"WebPush: info\0");
        info.extend_from_slice(&ua_bytes);
        info.extend_from_slice(as_bytes);
        let mut ikm_hmac = <Hmac<Sha256> as Mac>::new_from_slice(&prk_key)
            .map_err(|_| Error::Crypto("invalid PRK key".to_string()))?;
        ikm_hmac.update(&info);
        let ikm = ikm_hmac.finalize().into_bytes();

        let mut salt = [0u8; 16];
        rand::RngCore::fill_bytes(&mut OsRng, &mut salt);
        let mut extract = <Hmac<Sha256> as Mac>::new_from_slice(&salt)
            .map_err(|_| Error::Crypto("invalid salt".to_string()))?;
        extract.update(&ikm);
        let prk = extract.finalize().into_bytes();

        let cek = Self::hkdf_expand(&prk, b"Content-Encoding: aes128gcm\0", 16)?;
        let nonce = Self::hkdf_expand(&prk, b"Content-Encoding: nonce\0", 12)?;

        let mut record = Vec::with_capacity(plaintext.len() + 1);
        record.extend_from_slice(plaintext);
        record.push(0x02);
        let cipher = Aes128Gcm::new_from_slice(&cek)
            .map_err(|_| Error::Crypto("invalid content encryption key".to_string()))?;
        let ciphertext = cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: &record,
                    aad: &[],
                },
            )
            .map_err(|_| Error::Crypto("Web Push payload encryption failed".to_string()))?;

        let mut body = Vec::with_capacity(21 + as_bytes.len() + ciphertext.len());
        body.extend_from_slice(&salt);
        body.extend_from_slice(&(RECORD_SIZE as u32).to_be_bytes());
        body.push(as_bytes.len() as u8);
        body.extend_from_slice(as_bytes);
        body.extend_from_slice(&ciphertext);
        Ok(body)
    }

    fn hkdf_expand(prk: &[u8], info: &[u8], length: usize) -> Result<Vec<u8>> {
        let mut hmac = <Hmac<Sha256> as Mac>::new_from_slice(prk)
            .map_err(|_| Error::Crypto("invalid HKDF key".to_string()))?;
        hmac.update(info);
        hmac.update(&[0x01]);
        let block = hmac.finalize().into_bytes();
        Ok(block[..length.min(block.len())].to_vec())
    }

    fn build_payload(request: &PushSendRequest) -> Vec<u8> {
        let notification = &request.notification;
        let payload = json!({
            "title": notification.title,
            "body": notification.body,
            "icon": notification.image_url,
            "badge": notification.badge,
            "tag": notification.collapse_key,
            "data": notification.data,
            "clickAction": notification.click_action,
            "silent": notification.silent,
        });
        serde_json::to_vec(&payload).unwrap_or_else(|_| b"{}".to_vec())
    }
}

#[async_trait]
impl PushProvider for WebPushClient {
    fn provider_code(&self) -> &'static str {
        WEB_PUSH_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        let subscription = match Self::parse_subscription(&request.target.token) {
            Ok(subscription) => subscription,
            Err(error) => {
                return Ok(PushDeliveryResult::rejected(
                    "INVALID_SUBSCRIPTION",
                    error.to_string().chars().take(300).collect::<String>(),
                    false,
                    true,
                ));
            }
        };
        let payload = Self::build_payload(request);
        let body = match Self::encrypt_payload(&subscription, &payload) {
            Ok(body) => body,
            Err(error) => {
                return Ok(PushDeliveryResult::rejected(
                    "ENCRYPTION_ERROR",
                    error.to_string().chars().take(300).collect::<String>(),
                    false,
                    false,
                ));
            }
        };
        let authorization = self.vapid_authorization(&subscription.endpoint)?;
        let ttl = request
            .notification
            .ttl_seconds
            .unwrap_or(DEFAULT_TTL_SECONDS);
        let urgency = match request.notification.priority {
            PushPriority::Low => "very-low",
            PushPriority::Normal => "normal",
            PushPriority::High | PushPriority::Urgent => "high",
        };
        let mut builder = HttpRequest::new(HttpMethod::Post, subscription.endpoint)
            .header("Authorization", authorization)
            .header("TTL", ttl.to_string())
            .header("Urgency", urgency)
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream");
        if let Some(topic) = &request.notification.collapse_key {
            builder = builder.header("Topic", topic.chars().take(32).collect::<String>());
        }
        let response = self
            .transport
            .send(builder.raw_body(body, "application/octet-stream"))
            .await?;
        if (200..300).contains(&response.status) {
            let provider_message_id = response
                .header("location")
                .map(str::to_owned)
                .or_else(|| response.header("x-message-id").map(str::to_owned));
            return Ok(PushDeliveryResult::accepted(provider_message_id));
        }
        let text = response.text_lossy();
        let token_invalid = matches!(response.status, 404 | 410);
        let retryable = matches!(response.status, 429 | 500 | 502 | 503 | 504);
        let message = if text.trim().is_empty() {
            format!("Web Push service returned HTTP {}", response.status)
        } else {
            text.chars().take(300).collect::<String>()
        };
        Ok(PushDeliveryResult::rejected(
            format!("HTTP_{}", response.status),
            message,
            retryable,
            token_invalid,
        ))
    }
}

/// Builds and encrypts a payload for one subscription using a caller-provided
/// ephemeral key. Exposed for deterministic protocol tests and server-side
/// diagnostics.
///
/// # Errors
///
/// Returns crypto or input errors for malformed subscription keys.
pub fn encrypt_web_push_payload(
    subscription_json: &str,
    payload: &[u8],
    ephemeral_private_key_b64: &str,
) -> Result<Vec<u8>> {
    let subscription = WebPushClient::parse_subscription(subscription_json)?;
    let key_bytes = URL_SAFE_NO_PAD
        .decode(ephemeral_private_key_b64.trim())
        .map_err(|error| Error::Crypto(format!("invalid ephemeral key: {error}")))?;
    let ephemeral = SecretKey::from_slice(&key_bytes)
        .map_err(|error| Error::Crypto(format!("invalid ephemeral key: {error}")))?;
    WebPushClient::encrypt_payload_with_key(&subscription, payload, &ephemeral)
}

/// Decrypts an `aes128gcm` payload for a receiver private key. Intended for
/// diagnostics and protocol conformance tests.
///
/// # Errors
///
/// Returns crypto or input errors when the body or keys are malformed.
pub fn decrypt_web_push_payload(
    subscription_json: &str,
    receiver_private_key_b64: &str,
    body: &[u8],
) -> Result<(Vec<u8>, Value)> {
    let subscription = WebPushClient::parse_subscription(subscription_json)?;
    let receiver_bytes = URL_SAFE_NO_PAD
        .decode(receiver_private_key_b64.trim())
        .map_err(|error| Error::Crypto(format!("invalid receiver key: {error}")))?;
    let receiver = SecretKey::from_slice(&receiver_bytes)
        .map_err(|error| Error::Crypto(format!("invalid receiver key: {error}")))?;
    if body.len() < 21 {
        return Err(Error::InvalidResponse(
            "aes128gcm body is truncated".to_string(),
        ));
    }
    let salt = &body[..16];
    let id_len = body[20] as usize;
    if body.len() < 21 + id_len {
        return Err(Error::InvalidResponse(
            "aes128gcm key id is truncated".to_string(),
        ));
    }
    let as_bytes = &body[21..21 + id_len];
    let ciphertext = &body[21 + id_len..];
    let as_public = PublicKey::from_sec1_bytes(as_bytes)
        .map_err(|error| Error::Crypto(format!("invalid sender key: {error}")))?;
    let ua_bytes = URL_SAFE_NO_PAD
        .decode(subscription.keys.p256dh.trim())
        .map_err(|error| Error::Crypto(format!("invalid p256dh key: {error}")))?;
    let auth_secret = URL_SAFE_NO_PAD
        .decode(subscription.keys.auth.trim())
        .map_err(|error| Error::Crypto(format!("invalid auth secret: {error}")))?;
    let shared = p256::ecdh::diffie_hellman(receiver.to_nonzero_scalar(), as_public.as_affine());
    let ecdh_secret = shared.raw_secret_bytes();
    let mut prk_hmac = <Hmac<Sha256> as Mac>::new_from_slice(&auth_secret)
        .map_err(|_| Error::Crypto("invalid auth secret".to_string()))?;
    prk_hmac.update(&ecdh_secret);
    let prk_key = prk_hmac.finalize().into_bytes();
    let mut info = Vec::with_capacity(19 + ua_bytes.len() + as_bytes.len());
    info.extend_from_slice(b"WebPush: info\0");
    info.extend_from_slice(&ua_bytes);
    info.extend_from_slice(as_bytes);
    let mut ikm_hmac = <Hmac<Sha256> as Mac>::new_from_slice(&prk_key)
        .map_err(|_| Error::Crypto("invalid PRK key".to_string()))?;
    ikm_hmac.update(&info);
    let ikm = ikm_hmac.finalize().into_bytes();
    let mut extract = <Hmac<Sha256> as Mac>::new_from_slice(salt)
        .map_err(|_| Error::Crypto("invalid salt".to_string()))?;
    extract.update(&ikm);
    let prk = extract.finalize().into_bytes();
    let cek = WebPushClient::hkdf_expand(&prk, b"Content-Encoding: aes128gcm\0", 16)?;
    let nonce = WebPushClient::hkdf_expand(&prk, b"Content-Encoding: nonce\0", 12)?;
    let cipher = Aes128Gcm::new_from_slice(&cek)
        .map_err(|_| Error::Crypto("invalid content encryption key".to_string()))?;
    let mut plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext)
        .map_err(|_| Error::Crypto("Web Push payload decryption failed".to_string()))?;
    if plaintext.last() == Some(&0x02) {
        plaintext.pop();
    }
    let value: Value = serde_json::from_slice(&plaintext)?;
    Ok((plaintext, value))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use sdkwork_open_push::{PushDeviceType, PushNotification, PushPlatform, PushTarget};
    use std::collections::BTreeMap;

    fn subscription_fixture() -> (String, String) {
        let receiver = SecretKey::random(&mut OsRng);
        let public = receiver.public_key().to_encoded_point(false);
        let auth = URL_SAFE_NO_PAD.encode(b"0123456789abcdef");
        let subscription = json!({
            "endpoint": "https://push.example.test/send/abc",
            "keys": {
                "p256dh": URL_SAFE_NO_PAD.encode(public.as_bytes()),
                "auth": auth,
            }
        });
        (
            subscription.to_string(),
            URL_SAFE_NO_PAD.encode(receiver.to_bytes()),
        )
    }

    #[test]
    fn rfc8291_round_trip_encrypts_and_decrypts_payload() {
        let (subscription, receiver_key) = subscription_fixture();
        let ephemeral = SecretKey::random(&mut OsRng);
        let encrypted = encrypt_web_push_payload(
            &subscription,
            br#"{"title":"Hello"}"#,
            &URL_SAFE_NO_PAD.encode(ephemeral.to_bytes()),
        )
        .expect("encrypt");
        let (_, value) =
            decrypt_web_push_payload(&subscription, &receiver_key, &encrypted).expect("decrypt");
        assert_eq!(value["title"], "Hello");
    }

    #[test]
    fn generates_vapid_keys() {
        let (public, private) = WebPushClient::generate_vapid_keys().expect("keys");
        assert_eq!(URL_SAFE_NO_PAD.decode(&public).expect("public").len(), 65);
        assert_eq!(URL_SAFE_NO_PAD.decode(&private).expect("private").len(), 32);
    }

    #[tokio::test]
    async fn sends_vapid_request_with_encrypted_body() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(201, Vec::new(), "application/octet-stream");
        let (public, private) = WebPushClient::generate_vapid_keys().expect("keys");
        let client = WebPushClient::new(
            WebPushConfig {
                subject: "mailto:push@example.test".to_string(),
                public_key: public,
                private_key: private,
            },
            transport.clone(),
        )
        .expect("client");
        let (subscription, _) = subscription_fixture();
        let mut data = BTreeMap::new();
        data.insert("orderId".to_string(), "42".to_string());
        let request = PushSendRequest {
            target: PushTarget {
                token: subscription,
                platform: PushPlatform::Web,
                device_type: PushDeviceType::Web,
            },
            notification: PushNotification {
                title: Some("Hello".to_string()),
                body: Some("World".to_string()),
                data,
                ..PushNotification::default()
            },
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.url, "https://push.example.test/send/abc");
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value.starts_with("vapid t="))
        );
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name == "Content-Encoding" && value == "aes128gcm")
        );
        assert!(
            sent.body
                .as_deref()
                .is_some_and(|body| body.len() > 21 + 65)
        );
    }

    #[test]
    fn rejects_mismatched_vapid_key_pair() {
        let (_, private) = WebPushClient::generate_vapid_keys().expect("keys");
        let (other_public, _) = WebPushClient::generate_vapid_keys().expect("other keys");
        let transport = Arc::new(MockTransport::new());
        let error = WebPushClient::new(
            WebPushConfig {
                subject: "mailto:push@example.test".to_string(),
                public_key: other_public,
                private_key: private,
            },
            transport,
        )
        .expect_err("mismatched keys must fail");
        assert!(error.to_string().contains("does not match"));
    }
}

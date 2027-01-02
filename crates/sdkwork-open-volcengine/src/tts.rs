//! Volcengine Speech TTS HTTP client.
//!
//! Signs `SubmitTask` requests with the Volcengine V4 HMAC-SHA256 scheme
//! and returns the base64 audio payload.

use std::fmt;
use std::sync::Arc;

use chrono::Utc;
use hmac::{Hmac, Mac as _};
use sdkwork_open_core::oauth::generate_nonce;
use sdkwork_open_core::transport::{HttpMethod, HttpRequest, HttpTransport};
use sdkwork_open_core::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// Volcengine Speech API host.
pub const VOLCENGINE_SPEECH_HOST: &str = "openspeech.bytedance.com";
/// Volcengine Speech service name used in signing.
pub const VOLCENGINE_SPEECH_SERVICE: &str = "openspeech";
/// Volcengine Speech region used in signing.
pub const VOLCENGINE_SPEECH_REGION: &str = "cn-north-1";
/// Volcengine Speech default endpoint.
pub const VOLCENGINE_SPEECH_ENDPOINT: &str = "https://openspeech.bytedance.com/api/v1";
/// Volcengine Speech action submitted for synthesis.
pub const VOLCENGINE_SPEECH_ACTION: &str = "SubmitTask";
/// Volcengine Speech API version.
pub const VOLCENGINE_SPEECH_VERSION: &str = "2020-12-03";
/// Default Volcengine TTS cluster.
pub const VOLCENGINE_SPEECH_DEFAULT_CLUSTER: &str = "volcano_tts";
/// Default Volcengine TTS voice.
pub const VOLCENGINE_SPEECH_DEFAULT_VOICE: &str = "BV001_streaming";
/// Default Volcengine TTS encoding.
pub const VOLCENGINE_SPEECH_DEFAULT_ENCODING: &str = "mp3";
/// Default Volcengine TTS sample rate in hertz.
pub const VOLCENGINE_SPEECH_DEFAULT_SAMPLE_RATE: i32 = 24_000;

/// High-level parameters for one Volcengine TTS synthesis request.
#[derive(Debug, Clone, PartialEq)]
pub struct VolcengineTtsRequest {
    /// Volcengine Speech application id.
    pub appid: String,
    /// Volcengine Speech access token.
    pub token: String,
    /// TTS cluster.
    pub cluster: String,
    /// Voice type.
    pub voice_type: String,
    /// Audio encoding.
    pub encoding: String,
    /// Text to synthesize.
    pub text: String,
    /// MP3 compression rate.
    pub compression_rate: i32,
    /// Output sample rate in hertz.
    pub rate: i32,
    /// Speaking speed ratio.
    pub speed_ratio: f32,
    /// Volume ratio.
    pub volume_ratio: f32,
    /// Pitch ratio.
    pub pitch_ratio: f32,
    /// Text type, normally `plain`.
    pub text_type: String,
    /// Synthesis event, normally `Start`.
    pub event: String,
}

impl VolcengineTtsRequest {
    /// Creates a request with the documented Volcengine TTS defaults.
    #[must_use]
    pub fn new(
        appid: impl Into<String>,
        token: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            appid: appid.into(),
            token: token.into(),
            cluster: VOLCENGINE_SPEECH_DEFAULT_CLUSTER.to_string(),
            voice_type: VOLCENGINE_SPEECH_DEFAULT_VOICE.to_string(),
            encoding: VOLCENGINE_SPEECH_DEFAULT_ENCODING.to_string(),
            text: text.into(),
            compression_rate: 1,
            rate: VOLCENGINE_SPEECH_DEFAULT_SAMPLE_RATE,
            speed_ratio: 1.0,
            volume_ratio: 1.0,
            pitch_ratio: 1.0,
            text_type: "plain".to_string(),
            event: "Start".to_string(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct WireBody {
    app: AppInfo,
    user: UserInfo,
    audio: AudioInfo,
    request: RequestInfo,
}

#[derive(Serialize)]
struct AppInfo {
    appid: String,
    token: String,
    cluster: String,
}

#[derive(Serialize)]
struct UserInfo {
    uid: String,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct AudioInfo {
    voice_type: String,
    encoding: String,
    compression_rate: i32,
    rate: i32,
    speed_ratio: f32,
    volume_ratio: f32,
    pitch_ratio: f32,
    event: String,
    text: String,
    text_type: String,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct RequestInfo {
    reqid: String,
    timestamp: String,
}

#[derive(Deserialize)]
struct WireResponse {
    code: i32,
    #[serde(default)]
    message: String,
    data: Option<WireData>,
}

#[derive(Deserialize)]
struct WireData {
    payload: String,
}

/// Result of a Volcengine TTS synthesis request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolcengineTtsResponse {
    /// Request id sent with the request.
    pub reqid: String,
    /// Base64-encoded audio payload.
    pub audio_base64: String,
}

/// Volcengine Speech TTS client.
#[derive(Clone)]
pub struct VolcengineTtsClient {
    access_key_id: String,
    secret_access_key: String,
    endpoint: String,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for VolcengineTtsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VolcengineTtsClient")
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

impl VolcengineTtsClient {
    /// Creates a client from an access key id and secret access key.
    #[must_use]
    pub fn new(
        access_key_id: impl Into<String>,
        secret_access_key: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            access_key_id: access_key_id.into(),
            secret_access_key: secret_access_key.into(),
            endpoint: VOLCENGINE_SPEECH_ENDPOINT.to_string(),
            transport,
        }
    }

    /// Replaces the Speech endpoint (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into().trim_end_matches('/').to_string();
        self
    }

    /// Submits a synthesis task and returns the base64 audio payload.
    ///
    /// # Errors
    ///
    /// Returns input, transport, signing, or Volcengine provider errors.
    pub async fn synthesize(
        &self,
        request: &VolcengineTtsRequest,
    ) -> Result<VolcengineTtsResponse> {
        if request.appid.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Volcengine TTS appid is required".to_string(),
            ));
        }
        if request.token.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Volcengine TTS token is required".to_string(),
            ));
        }
        if request.text.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Volcengine TTS synthesis text is required".to_string(),
            ));
        }
        if self.access_key_id.trim().is_empty() || self.secret_access_key.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Volcengine access key id and secret are required".to_string(),
            ));
        }
        let timestamp = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
        let reqid = format!("volc-{}", generate_nonce(24));
        let uid = generate_nonce(24);
        let wire = WireBody {
            app: AppInfo {
                appid: request.appid.clone(),
                token: request.token.clone(),
                cluster: request.cluster.clone(),
            },
            user: UserInfo { uid },
            audio: AudioInfo {
                voice_type: request.voice_type.clone(),
                encoding: request.encoding.clone(),
                compression_rate: request.compression_rate,
                rate: request.rate,
                speed_ratio: request.speed_ratio,
                volume_ratio: request.volume_ratio,
                pitch_ratio: request.pitch_ratio,
                event: request.event.clone(),
                text: request.text.clone(),
                text_type: request.text_type.clone(),
            },
            request: RequestInfo {
                reqid: reqid.clone(),
                timestamp: timestamp.clone(),
            },
        };
        let body = serde_json::to_string(&wire).map_err(Error::from)?;
        let mut url = url::Url::parse(&self.endpoint)?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("Action", VOLCENGINE_SPEECH_ACTION);
            pairs.append_pair("Version", VOLCENGINE_SPEECH_VERSION);
        }
        let host = url
            .host_str()
            .map(str::to_string)
            .unwrap_or_else(|| VOLCENGINE_SPEECH_HOST.to_string());
        let authorization = speech_authorization(
            &self.access_key_id,
            &self.secret_access_key,
            "POST",
            url.path(),
            &body,
            &timestamp,
            &host,
        )?;
        let http_request = HttpRequest::new(HttpMethod::Post, url.to_string())
            .raw_body(body.into_bytes(), "application/json")
            .header("Authorization", authorization)
            .header("X-Date", timestamp);
        let response = self.transport.send(http_request).await?;
        let text = response.text_lossy();
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "VOLCENGINE_SPEECH_HTTP_ERROR",
                text.chars().take(512).collect::<String>(),
                Some(response.status),
            ));
        }
        let parsed: WireResponse = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Volcengine Speech response is not valid: {error}"))
        })?;
        if parsed.code != 0 {
            return Err(Error::provider(
                format!("VOLCENGINE_SPEECH_{}", parsed.code),
                parsed.message,
                Some(response.status),
            ));
        }
        let data = parsed.data.ok_or_else(|| {
            Error::InvalidResponse("Volcengine Speech response is missing data".to_string())
        })?;
        if data.payload.trim().is_empty() {
            return Err(Error::InvalidResponse(
                "Volcengine Speech response returned an empty payload".to_string(),
            ));
        }
        Ok(VolcengineTtsResponse {
            reqid,
            audio_base64: data.payload,
        })
    }
}

fn sha256_hex(data: &str) -> String {
    hex::encode(Sha256::digest(data.as_bytes()))
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Result<Vec<u8>> {
    let mut mac =
        HmacSha256::new_from_slice(key).map_err(|error| Error::Crypto(error.to_string()))?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn speech_authorization(
    access_key_id: &str,
    secret_access_key: &str,
    method: &str,
    path: &str,
    body: &str,
    timestamp: &str,
    host: &str,
) -> Result<String> {
    let canonical_request = format!(
        "{method}\n{path}\n\nhost:{host}\nx-date:{timestamp}\n\nhost;x-date\n{}",
        sha256_hex(body)
    );
    let date = timestamp.get(..8).unwrap_or(timestamp);
    let credential_scope =
        format!("{date}/{VOLCENGINE_SPEECH_REGION}/{VOLCENGINE_SPEECH_SERVICE}/request");
    let string_to_sign = format!(
        "HMAC-SHA256\n{timestamp}\n{credential_scope}\n{}",
        sha256_hex(&canonical_request)
    );
    let k_date = hmac_sha256(secret_access_key.as_bytes(), date.as_bytes())?;
    let k_region = hmac_sha256(&k_date, VOLCENGINE_SPEECH_REGION.as_bytes())?;
    let k_service = hmac_sha256(&k_region, VOLCENGINE_SPEECH_SERVICE.as_bytes())?;
    let k_signing = hmac_sha256(&k_service, b"request")?;
    let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes())?);
    Ok(format!(
        "HMAC-SHA256 Credential={access_key_id}/{credential_scope}, SignedHeaders=host;x-date, Signature={signature}"
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use serde_json::{Value, json};

    #[tokio::test]
    async fn synthesize_signs_and_posts_submit_task() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"code": 0, "message": "Success", "data": {"payload": "YXVkaW8="}}))
            .expect("response");
        let client = VolcengineTtsClient::new("testid", "testsecret", transport.clone());
        let request = VolcengineTtsRequest::new("appid-1", "token-1", "hello");
        let response = client.synthesize(&request).await.expect("synthesis");
        assert_eq!(response.audio_base64, "YXVkaW8=");
        assert!(!response.reqid.is_empty());
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.method, HttpMethod::Post);
        assert!(
            sent.url
                .starts_with("https://openspeech.bytedance.com/api/v1?")
        );
        assert!(sent.url.contains("Action=SubmitTask"));
        assert!(sent.url.contains("Version=2020-12-03"));
        let authorization = sent
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("Authorization"))
            .map(|(_, value)| value.as_str())
            .expect("authorization");
        assert!(authorization.starts_with("HMAC-SHA256 Credential=testid/"));
        assert!(authorization.contains("SignedHeaders=host;x-date"));
        assert!(authorization.contains("Signature="));
        assert!(
            sent.headers
                .iter()
                .any(|(name, value)| name.eq_ignore_ascii_case("X-Date") && !value.is_empty())
        );
        let body: Value =
            serde_json::from_slice(sent.body.as_deref().expect("json body")).expect("json");
        assert_eq!(body["App"]["appid"], "appid-1");
        assert_eq!(body["App"]["token"], "token-1");
        assert_eq!(body["App"]["cluster"], "volcano_tts");
        assert_eq!(body["Audio"]["Text"], "hello");
        assert_eq!(body["Audio"]["Event"], "Start");
        assert_eq!(body["Audio"]["Rate"], 24_000);
        assert!(body["Request"]["Timestamp"].is_string());
    }

    #[tokio::test]
    async fn provider_error_code_is_preserved() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"code": 1001, "message": "invalid token"}))
            .expect("response");
        let client = VolcengineTtsClient::new("testid", "testsecret", transport.clone());
        let request = VolcengineTtsRequest::new("appid-1", "token-1", "hello");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("provider error");
        assert!(matches!(
            &error,
            Error::Provider { code, .. } if code == "VOLCENGINE_SPEECH_1001"
        ));
    }

    #[tokio::test]
    async fn http_error_is_reported() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(401, b"unauthorized".to_vec(), "text/plain");
        let client = VolcengineTtsClient::new("testid", "testsecret", transport.clone());
        let request = VolcengineTtsRequest::new("appid-1", "token-1", "hello");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("provider error");
        assert!(matches!(
            &error,
            Error::Provider { code, status: Some(401), .. } if code == "VOLCENGINE_SPEECH_HTTP_ERROR"
        ));
    }

    #[tokio::test]
    async fn blank_text_is_rejected_without_network() {
        let transport = Arc::new(MockTransport::new());
        let client = VolcengineTtsClient::new("testid", "testsecret", transport.clone());
        let request = VolcengineTtsRequest::new("appid-1", "token-1", "   ");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("invalid input");
        assert!(matches!(error, Error::InvalidInput(_)));
        assert!(transport.requests().is_empty());
    }

    #[tokio::test]
    async fn custom_endpoint_uses_its_own_host() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"code": 0, "message": "Success", "data": {"payload": "YXVkaW8="}}))
            .expect("response");
        let client = VolcengineTtsClient::new("testid", "testsecret", transport.clone())
            .with_endpoint("https://speech.example.test/api/v1");
        let request = VolcengineTtsRequest::new("appid-1", "token-1", "hello");
        client.synthesize(&request).await.expect("synthesis");
        let sent = transport.last_request().expect("request");
        assert!(sent.url.starts_with("https://speech.example.test/api/v1?"));
    }
}

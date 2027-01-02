//! Alibaba Cloud Intelligent Speech Interaction (NLS): tokens and synthesis.

use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use sdkwork_open_core::transport::{HttpMethod, HttpRequest, HttpTransport};
use sdkwork_open_core::{Error, Result};

use crate::{AliyunCredentials, AliyunRpcClient};

/// Alibaba Cloud NLS Meta default endpoint.
pub const NLS_META_DEFAULT_ENDPOINT: &str = "https://nls-meta.cn-shanghai.aliyuncs.com";
/// API version of the NLS Meta RPC service.
pub const NLS_META_API_VERSION: &str = "2019-02-28";
/// RPC action that creates a short-lived NLS access token.
pub const NLS_CREATE_TOKEN_ACTION: &str = "CreateToken";
/// Default NLS TTS gateway endpoint for the China (Shanghai) region.
pub const NLS_GATEWAY_DEFAULT_ENDPOINT: &str = "https://nls-gateway-cn-shanghai.aliyuncs.com";
/// Path of the NLS RESTful streaming synthesis API.
pub const NLS_TTS_PATH: &str = "/stream/v1/tts";
/// Default voice used by NLS TTS.
pub const NLS_TTS_DEFAULT_VOICE: &str = "xiaoyun";
/// Default audio format used by NLS TTS.
pub const NLS_TTS_DEFAULT_FORMAT: &str = "wav";
/// Default sample rate used by NLS TTS.
pub const NLS_TTS_DEFAULT_SAMPLE_RATE: u32 = 16000;
/// Default volume used by NLS TTS (0-100).
pub const NLS_TTS_DEFAULT_VOLUME: i32 = 50;
/// Default speech rate used by NLS TTS (-500..=500).
pub const NLS_TTS_DEFAULT_SPEECH_RATE: i32 = 0;
/// Default pitch rate used by NLS TTS (-500..=500).
pub const NLS_TTS_DEFAULT_PITCH_RATE: i32 = 0;

/// A short-lived Alibaba Cloud NLS access token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliyunNlsToken {
    /// Opaque token id passed to NLS gateway requests.
    pub id: String,
    /// Expiry time as a Unix timestamp in seconds.
    pub expire_time: i64,
}

/// Client that obtains NLS access tokens through the `CreateToken` RPC action.
#[derive(Clone)]
pub struct AliyunNlsTokenClient {
    client: AliyunRpcClient,
}

impl AliyunNlsTokenClient {
    /// Creates a token client from Alibaba Cloud credentials.
    #[must_use]
    pub fn new(credentials: AliyunCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            client: AliyunRpcClient::new(
                NLS_META_DEFAULT_ENDPOINT,
                NLS_META_API_VERSION,
                credentials,
                transport,
            ),
        }
    }

    /// Replaces the NLS Meta endpoint (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.client = AliyunRpcClient::new(
            endpoint,
            NLS_META_API_VERSION,
            self.client.credentials.clone(),
            self.client.transport.clone(),
        );
        self
    }

    /// Requests a fresh NLS access token.
    ///
    /// # Errors
    ///
    /// Returns transport, configuration, or provider errors, including a
    /// malformed `CreateToken` response.
    pub async fn create_token(&self) -> Result<AliyunNlsToken> {
        let response = self.client.call(NLS_CREATE_TOKEN_ACTION, &[]).await?;
        let token = response.get("Token").ok_or_else(|| {
            Error::InvalidResponse("Aliyun NLS CreateToken response is missing Token".to_string())
        })?;
        let id = token
            .get("Id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| {
                Error::InvalidResponse(
                    "Aliyun NLS CreateToken response is missing Token.Id".to_string(),
                )
            })?;
        let expire_time = token
            .get("ExpireTime")
            .and_then(Value::as_i64)
            .ok_or_else(|| {
                Error::InvalidResponse(
                    "Aliyun NLS CreateToken response is missing Token.ExpireTime".to_string(),
                )
            })?;
        Ok(AliyunNlsToken {
            id: id.to_string(),
            expire_time,
        })
    }
}

/// Text and voice parameters for one NLS RESTful synthesis request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliyunNlsSynthesisRequest {
    /// NLS project appkey.
    pub appkey: String,
    /// NLS access token from [`AliyunNlsTokenClient`].
    pub token: String,
    /// Text to synthesize.
    pub text: String,
    /// Output audio format (`wav`, `mp3`, `pcm`, or `opus`).
    pub format: String,
    /// Output sample rate in hertz.
    pub sample_rate: u32,
    /// Voice name.
    pub voice: String,
    /// Volume in the range 0-100.
    pub volume: i32,
    /// Speech rate in the range -500..=500.
    pub speech_rate: i32,
    /// Pitch rate in the range -500..=500.
    pub pitch_rate: i32,
}

impl AliyunNlsSynthesisRequest {
    /// Creates a synthesis request with the documented NLS defaults.
    #[must_use]
    pub fn new(
        appkey: impl Into<String>,
        token: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            appkey: appkey.into(),
            token: token.into(),
            text: text.into(),
            format: NLS_TTS_DEFAULT_FORMAT.to_string(),
            sample_rate: NLS_TTS_DEFAULT_SAMPLE_RATE,
            voice: NLS_TTS_DEFAULT_VOICE.to_string(),
            volume: NLS_TTS_DEFAULT_VOLUME,
            speech_rate: NLS_TTS_DEFAULT_SPEECH_RATE,
            pitch_rate: NLS_TTS_DEFAULT_PITCH_RATE,
        }
    }
}

#[derive(Serialize)]
struct WireSynthesisRequest<'a> {
    appkey: &'a str,
    token: &'a str,
    text: &'a str,
    format: &'a str,
    sample_rate: u32,
    voice: &'a str,
    volume: i32,
    speech_rate: i32,
    pitch_rate: i32,
}

/// Client for the NLS RESTful streaming TTS endpoint.
#[derive(Clone)]
pub struct AliyunNlsTtsClient {
    endpoint: String,
    transport: Arc<dyn HttpTransport>,
}

impl AliyunNlsTtsClient {
    /// Creates a synthesis client for the default NLS gateway.
    #[must_use]
    pub fn new(transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            endpoint: NLS_GATEWAY_DEFAULT_ENDPOINT.to_string(),
            transport,
        }
    }

    /// Replaces the NLS gateway endpoint (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into().trim_end_matches('/').to_string();
        self
    }

    /// Synthesizes speech and returns the raw audio bytes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when required request fields are blank,
    /// transport errors, or provider errors decoded from a JSON error body.
    pub async fn synthesize(&self, request: &AliyunNlsSynthesisRequest) -> Result<Vec<u8>> {
        if request.appkey.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Aliyun NLS appkey is required".to_string(),
            ));
        }
        if request.token.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Aliyun NLS token is required".to_string(),
            ));
        }
        if request.text.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Aliyun NLS synthesis text is required".to_string(),
            ));
        }
        if request.voice.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Aliyun NLS voice is required".to_string(),
            ));
        }
        let wire = WireSynthesisRequest {
            appkey: &request.appkey,
            token: &request.token,
            text: &request.text,
            format: &request.format,
            sample_rate: request.sample_rate,
            voice: &request.voice,
            volume: request.volume,
            speech_rate: request.speech_rate,
            pitch_rate: request.pitch_rate,
        };
        let url = format!("{}{}", self.endpoint, NLS_TTS_PATH);
        let http_request = HttpRequest::new(HttpMethod::Post, url).json_body(&wire)?;
        let response = self.transport.send(http_request).await?;
        if let Some((code, message)) = parse_nls_error(&response.body) {
            return Err(Error::provider(code, message, Some(response.status)));
        }
        if !(200..300).contains(&response.status) {
            let body: String = response.text_lossy().chars().take(300).collect();
            return Err(Error::provider(
                "ALIYUN_NLS_HTTP_ERROR",
                body,
                Some(response.status),
            ));
        }
        if response.body.is_empty() {
            return Err(Error::InvalidResponse(
                "Aliyun NLS synthesis returned an empty audio body".to_string(),
            ));
        }
        Ok(response.body)
    }
}

fn parse_nls_error(body: &[u8]) -> Option<(String, String)> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let status = value.get("status").and_then(Value::as_i64)?;
    let message = value
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("Aliyun NLS synthesis failed")
        .to_string();
    Some((format!("ALIYUN_NLS_{status}"), message))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use serde_json::json;

    #[test]
    fn nls_endpoints_are_https() {
        assert!(NLS_META_DEFAULT_ENDPOINT.starts_with("https://"));
        assert!(NLS_GATEWAY_DEFAULT_ENDPOINT.starts_with("https://"));
        assert!(NLS_TTS_PATH.starts_with('/'));
    }

    #[tokio::test]
    async fn create_token_calls_signed_meta_rpc() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"Token": {"Id": "token-abc", "ExpireTime": 1_700_000_000i64}}))
            .expect("response");
        let client = AliyunNlsTokenClient::new(
            AliyunCredentials::new("testid", "testsecret"),
            transport.clone(),
        );
        let token = client.create_token().await.expect("token");
        assert_eq!(token.id, "token-abc");
        assert_eq!(token.expire_time, 1_700_000_000);
        let request = transport.last_request().expect("request");
        assert_eq!(request.method, HttpMethod::Get);
        assert!(
            request
                .url
                .starts_with("https://nls-meta.cn-shanghai.aliyuncs.com/?")
        );
        assert!(request.url.contains("Action=CreateToken"));
        assert!(request.url.contains("Version=2019-02-28"));
        assert!(request.url.contains("Signature="));
    }

    #[tokio::test]
    async fn create_token_rejects_missing_token_fields() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"RequestId": "r-1"}))
            .expect("response");
        let client = AliyunNlsTokenClient::new(
            AliyunCredentials::new("testid", "testsecret"),
            transport.clone(),
        );
        let error = client.create_token().await.expect_err("invalid response");
        assert!(matches!(error, Error::InvalidResponse(_)));
    }

    #[tokio::test]
    async fn synthesize_posts_json_and_returns_audio() {
        let transport = Arc::new(MockTransport::new());
        let audio = b"RIFF-smoke-audio".to_vec();
        transport.push_response(200, audio.clone(), "audio/wav");
        let client = AliyunNlsTtsClient::new(transport.clone());
        let mut request = AliyunNlsSynthesisRequest::new("appkey-1", "token-1", "hello");
        request.format = "mp3".to_string();
        request.sample_rate = 48_000;
        request.voice = "xiaoyun".to_string();
        request.volume = 60;
        request.speech_rate = -10;
        request.pitch_rate = 5;
        let bytes = client.synthesize(&request).await.expect("audio");
        assert_eq!(bytes, audio);
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.method, HttpMethod::Post);
        assert_eq!(
            sent.url,
            "https://nls-gateway-cn-shanghai.aliyuncs.com/stream/v1/tts"
        );
        assert!(sent.headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("Content-Type") && value.starts_with("application/json")
        }));
        let body: Value =
            serde_json::from_slice(sent.body.as_deref().expect("json body")).expect("json");
        assert_eq!(body["appkey"], "appkey-1");
        assert_eq!(body["token"], "token-1");
        assert_eq!(body["text"], "hello");
        assert_eq!(body["format"], "mp3");
        assert_eq!(body["sample_rate"], 48_000);
        assert_eq!(body["voice"], "xiaoyun");
        assert_eq!(body["volume"], 60);
        assert_eq!(body["speech_rate"], -10);
        assert_eq!(body["pitch_rate"], 5);
    }

    #[tokio::test]
    async fn synthesize_supports_custom_gateway_endpoint() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, b"audio".to_vec(), "audio/mpeg");
        let client =
            AliyunNlsTtsClient::new(transport.clone()).with_endpoint("https://nls.example.test/");
        let request = AliyunNlsSynthesisRequest::new("appkey-1", "token-1", "hello");
        client.synthesize(&request).await.expect("audio");
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.url, "https://nls.example.test/stream/v1/tts");
    }

    #[tokio::test]
    async fn synthesize_surfaces_json_provider_error() {
        let transport = Arc::new(MockTransport::new());
        let body = serde_json::to_vec(&json!({
            "status": 40000001,
            "message": "The token is invalid."
        }))
        .expect("json");
        transport.push_response(200, body, "application/json");
        let client = AliyunNlsTtsClient::new(transport.clone());
        let request = AliyunNlsSynthesisRequest::new("appkey-1", "token-1", "hello");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("provider error");
        assert!(matches!(
            &error,
            Error::Provider { code, .. } if code == "ALIYUN_NLS_40000001"
        ));
        if let Error::Provider { message, .. } = error {
            assert!(message.contains("token is invalid"));
        }
    }

    #[tokio::test]
    async fn synthesize_rejects_blank_text_without_a_request() {
        let transport = Arc::new(MockTransport::new());
        let client = AliyunNlsTtsClient::new(transport.clone());
        let request = AliyunNlsSynthesisRequest::new("appkey-1", "token-1", "   ");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("invalid input");
        assert!(matches!(error, Error::InvalidInput(_)));
        assert!(transport.requests().is_empty());
    }
}

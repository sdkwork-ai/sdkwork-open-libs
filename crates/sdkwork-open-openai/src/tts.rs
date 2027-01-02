//! OpenAI text-to-speech synthesis client.

use std::fmt;
use std::sync::Arc;

use sdkwork_open_core::transport::{HttpMethod, HttpRequest, HttpTransport};
use sdkwork_open_core::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// OpenAI API origin.
pub const OPENAI_API_ORIGIN: &str = "https://api.openai.com";
/// OpenAI text-to-speech synthesis endpoint.
pub const OPENAI_TTS_SPEECH_URL: &str = "https://api.openai.com/v1/audio/speech";
/// OpenAI models list endpoint.
pub const OPENAI_MODELS_URL: &str = "https://api.openai.com/v1/models";

/// Request body for OpenAI text-to-speech synthesis.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OpenAiTtsRequest {
    /// Model name, for example `tts-1` or `tts-1-hd`.
    pub model: String,
    /// Text to synthesize.
    pub input: String,
    /// Voice name, for example `alloy`.
    pub voice: String,
    /// Audio response format (`mp3`, `opus`, `aac`, `flac`, or `wav`).
    pub response_format: String,
    /// Speaking speed (0.25-4.0).
    pub speed: f32,
}

impl OpenAiTtsRequest {
    /// Creates a request with the `tts-1` model, `mp3` output, and normal speed.
    #[must_use]
    pub fn new(input: impl Into<String>, voice: impl Into<String>) -> Self {
        Self {
            model: "tts-1".to_string(),
            input: input.into(),
            voice: voice.into(),
            response_format: "mp3".to_string(),
            speed: 1.0,
        }
    }
}

#[derive(Debug, Deserialize)]
struct OpenAiErrorEnvelope {
    error: OpenAiErrorBody,
}

#[derive(Debug, Deserialize)]
struct OpenAiErrorBody {
    message: String,
    #[serde(rename = "type")]
    error_type: Option<String>,
    code: Option<String>,
}

/// OpenAI text-to-speech client.
#[derive(Clone)]
pub struct OpenAiTtsClient {
    api_key: String,
    endpoint: String,
    models_endpoint: String,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for OpenAiTtsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenAiTtsClient")
            .field("endpoint", &self.endpoint)
            .field("models_endpoint", &self.models_endpoint)
            .finish_non_exhaustive()
    }
}

impl OpenAiTtsClient {
    /// Creates a client authenticated with an OpenAI API key.
    #[must_use]
    pub fn new(api_key: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            api_key: api_key.into(),
            endpoint: OPENAI_TTS_SPEECH_URL.to_string(),
            models_endpoint: OPENAI_MODELS_URL.to_string(),
            transport,
        }
    }

    /// Replaces the speech synthesis endpoint (custom gateway or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into().trim_end_matches('/').to_string();
        self
    }

    /// Replaces the models list endpoint.
    #[must_use]
    pub fn with_models_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.models_endpoint = endpoint.into().trim_end_matches('/').to_string();
        self
    }

    fn validate(&self) -> Result<()> {
        if self.api_key.trim().is_empty() {
            return Err(Error::InvalidInput(
                "OpenAI API key is required".to_string(),
            ));
        }
        Ok(())
    }

    fn authorization(&self) -> String {
        format!("Bearer {}", self.api_key)
    }

    /// Synthesizes speech and returns the raw audio bytes.
    ///
    /// # Errors
    ///
    /// Returns input, transport, or OpenAI provider errors.
    pub async fn synthesize(&self, request: &OpenAiTtsRequest) -> Result<Vec<u8>> {
        self.validate()?;
        if request.input.trim().is_empty() {
            return Err(Error::InvalidInput(
                "OpenAI TTS input text is required".to_string(),
            ));
        }
        if request.voice.trim().is_empty() {
            return Err(Error::InvalidInput(
                "OpenAI TTS voice is required".to_string(),
            ));
        }
        let http_request = HttpRequest::new(HttpMethod::Post, &self.endpoint)
            .header("Authorization", self.authorization())
            .json_body(request)?;
        let response = self.transport.send(http_request).await?;
        if !(200..300).contains(&response.status) {
            return Err(openai_error(response.status, &response));
        }
        if response.body.is_empty() {
            return Err(Error::InvalidResponse(
                "OpenAI TTS returned an empty audio body".to_string(),
            ));
        }
        Ok(response.body)
    }

    /// Lists models from the OpenAI models endpoint.
    ///
    /// # Errors
    ///
    /// Returns input, transport, decoding, or OpenAI provider errors.
    pub async fn list_models(&self) -> Result<Value> {
        self.validate()?;
        let request = HttpRequest::new(HttpMethod::Get, &self.models_endpoint)
            .header("Authorization", self.authorization())
            .header("Accept", "application/json");
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            return Err(openai_error(response.status, &response));
        }
        serde_json::from_slice(&response.body).map_err(|error| {
            Error::InvalidResponse(format!("OpenAI models response is not JSON: {error}"))
        })
    }
}

fn openai_error(status: u16, response: &sdkwork_open_core::transport::HttpResponse) -> Error {
    let text = response.text_lossy();
    if let Ok(envelope) = serde_json::from_str::<OpenAiErrorEnvelope>(&text) {
        let code = envelope
            .error
            .code
            .as_deref()
            .or(envelope.error.error_type.as_deref())
            .unwrap_or("OPENAI_HTTP_ERROR")
            .to_string();
        return Error::provider(code, envelope.error.message, Some(status));
    }
    Error::provider(
        "OPENAI_HTTP_ERROR",
        text.chars().take(512).collect::<String>(),
        Some(status),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use serde_json::json;

    #[tokio::test]
    async fn synthesize_posts_json_and_returns_audio() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, b"mp3-audio".to_vec(), "audio/mpeg");
        let client = OpenAiTtsClient::new("test-key", transport.clone());
        let mut request = OpenAiTtsRequest::new("hello", "alloy");
        request.model = "tts-1-hd".to_string();
        request.response_format = "opus".to_string();
        request.speed = 1.25;
        let bytes = client.synthesize(&request).await.expect("audio");
        assert_eq!(bytes, b"mp3-audio");
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.method, HttpMethod::Post);
        assert_eq!(sent.url, OPENAI_TTS_SPEECH_URL);
        assert!(sent.headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("Authorization") && value == "Bearer test-key"
        }));
        let body: Value =
            serde_json::from_slice(sent.body.as_deref().expect("json body")).expect("json");
        assert_eq!(body["model"], "tts-1-hd");
        assert_eq!(body["input"], "hello");
        assert_eq!(body["voice"], "alloy");
        assert_eq!(body["response_format"], "opus");
    }

    #[tokio::test]
    async fn custom_endpoint_replaces_speech_url() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, b"audio".to_vec(), "audio/mpeg");
        let client = OpenAiTtsClient::new("test-key", transport.clone())
            .with_endpoint("https://tts.example.test/speak/");
        let request = OpenAiTtsRequest::new("hello", "alloy");
        client.synthesize(&request).await.expect("audio");
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.url, "https://tts.example.test/speak");
    }

    #[tokio::test]
    async fn provider_error_is_mapped() {
        let transport = Arc::new(MockTransport::new());
        let body = serde_json::to_vec(&json!({"error": {
            "message": "Invalid voice",
            "type": "invalid_request_error",
            "code": "invalid_value"
        }}))
        .expect("json");
        transport.push_response(400, body, "application/json");
        let client = OpenAiTtsClient::new("test-key", transport.clone());
        let request = OpenAiTtsRequest::new("hello", "missing");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("provider error");
        assert!(matches!(&error, Error::Provider { code, .. } if code == "invalid_value"));
        if let Error::Provider {
            message, status, ..
        } = error
        {
            assert!(message.contains("Invalid voice"));
            assert_eq!(status, Some(400));
        }
    }

    #[tokio::test]
    async fn blank_input_is_rejected_without_request() {
        let transport = Arc::new(MockTransport::new());
        let client = OpenAiTtsClient::new("test-key", transport.clone());
        let request = OpenAiTtsRequest::new("   ", "alloy");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("invalid input");
        assert!(matches!(error, Error::InvalidInput(_)));
        assert!(transport.requests().is_empty());
    }

    #[tokio::test]
    async fn list_models_gets_models_endpoint() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"data": [{"id": "tts-1"}]}))
            .expect("response");
        let client = OpenAiTtsClient::new("test-key", transport.clone());
        let models = client.list_models().await.expect("models");
        assert_eq!(models["data"][0]["id"], "tts-1");
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.method, HttpMethod::Get);
        assert_eq!(sent.url, OPENAI_MODELS_URL);
        assert!(sent.headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("Authorization") && value == "Bearer test-key"
        }));
    }
}

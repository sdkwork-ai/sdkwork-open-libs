//! Google Cloud Text-to-Speech REST client.
//!
//! Covers synthesis (`projects.locations.text.synthesize`) and the global
//! voice catalog (`voices.list`), authenticated with an API key.

use std::fmt;
use std::sync::Arc;

use sdkwork_open_core::transport::{HttpMethod, HttpRequest, HttpTransport};
use sdkwork_open_core::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Default Google Cloud Text-to-Speech API origin.
pub const GOOGLE_TTS_API_ORIGIN: &str = "https://texttospeech.googleapis.com";
/// Default sample rate used by the helper request constructor.
pub const GOOGLE_TTS_DEFAULT_SAMPLE_RATE: i32 = 24_000;
/// API key request header used by Google Cloud APIs.
pub const GOOGLE_API_KEY_HEADER: &str = "X-Goog-Api-Key";

/// Text input for a synthesis request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GoogleTtsInput {
    /// Plain text to synthesize.
    pub text: String,
}

/// Voice selection for a synthesis request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTtsVoiceSelection {
    /// BCP-47 language code, for example `en-US`.
    pub language_code: String,
    /// Voice name, for example `en-US-Neural2-F`.
    pub name: String,
    /// SSML gender (`FEMALE`, `MALE`, or `NEUTRAL`).
    pub ssml_gender: String,
}

/// Audio configuration for a synthesis request.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTtsAudioConfig {
    /// Audio encoding: `LINEAR16`, `MP3`, `FLAC`, or `OGG_OPUS`.
    pub audio_encoding: String,
    /// Output sample rate in hertz.
    pub sample_rate_hertz: i32,
    /// Speaking rate (0.25-4.0, 1.0 is normal).
    pub speaking_rate: f32,
    /// Pitch in semitones (-20.0 to 20.0).
    pub pitch: f32,
    /// Volume gain in dB (-96.0 to 16.0).
    pub volume_gain_db: f32,
}

/// Request body for Google Cloud Text-to-Speech synthesis.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTtsSynthesisRequest {
    /// Text input.
    pub input: GoogleTtsInput,
    /// Voice selection.
    pub voice: GoogleTtsVoiceSelection,
    /// Audio output configuration.
    pub audio_config: GoogleTtsAudioConfig,
}

impl GoogleTtsSynthesisRequest {
    /// Creates a request with default rate, pitch, and volume settings.
    #[must_use]
    pub fn new(
        text: impl Into<String>,
        language_code: impl Into<String>,
        voice_name: impl Into<String>,
        audio_encoding: impl Into<String>,
    ) -> Self {
        Self {
            input: GoogleTtsInput { text: text.into() },
            voice: GoogleTtsVoiceSelection {
                language_code: language_code.into(),
                name: voice_name.into(),
                ssml_gender: "NEUTRAL".to_string(),
            },
            audio_config: GoogleTtsAudioConfig {
                audio_encoding: audio_encoding.into(),
                sample_rate_hertz: GOOGLE_TTS_DEFAULT_SAMPLE_RATE,
                speaking_rate: 1.0,
                pitch: 0.0,
                volume_gain_db: 0.0,
            },
        }
    }
}

/// Response from Google Cloud Text-to-Speech synthesis.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTtsSynthesisResponse {
    /// Base64-encoded audio bytes.
    pub audio_content: String,
}

/// One entry from the Google Cloud Text-to-Speech voice catalog.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTtsVoice {
    /// Supported BCP-47 language codes.
    #[serde(default)]
    pub language_codes: Vec<String>,
    /// Voice name.
    pub name: String,
    /// SSML gender reported by the API.
    #[serde(default)]
    pub ssml_gender: Option<String>,
    /// Native sample rate reported by the API.
    #[serde(default)]
    pub natural_sample_rate_hertz: Option<i32>,
}

/// Google Cloud Text-to-Speech client.
#[derive(Clone)]
pub struct GoogleTtsClient {
    project_id: String,
    api_key: String,
    origin: String,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for GoogleTtsClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GoogleTtsClient")
            .field("project_id", &self.project_id)
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

impl GoogleTtsClient {
    /// Creates a client for one Google Cloud project.
    #[must_use]
    pub fn new(
        project_id: impl Into<String>,
        api_key: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            project_id: project_id.into(),
            api_key: api_key.into(),
            origin: GOOGLE_TTS_API_ORIGIN.to_string(),
            transport,
        }
    }

    /// Replaces the API origin (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = origin.into().trim_end_matches('/').to_string();
        self
    }

    fn synthesize_url(&self) -> String {
        format!(
            "{}/v1/projects/{}/locations/global/text:synthesize",
            self.origin, self.project_id
        )
    }

    fn voices_url(&self) -> String {
        format!("{}/v1/voices", self.origin)
    }

    fn validate(&self) -> Result<()> {
        if self.project_id.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Google TTS project id is required".to_string(),
            ));
        }
        if self.api_key.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Google TTS API key is required".to_string(),
            ));
        }
        Ok(())
    }

    /// Synthesizes speech and returns the base64 audio content.
    ///
    /// # Errors
    ///
    /// Returns input, transport, or Google provider errors.
    pub async fn synthesize(
        &self,
        request: &GoogleTtsSynthesisRequest,
    ) -> Result<GoogleTtsSynthesisResponse> {
        self.validate()?;
        if request.input.text.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Google TTS synthesis text is required".to_string(),
            ));
        }
        let http_request = HttpRequest::new(HttpMethod::Post, self.synthesize_url())
            .header(GOOGLE_API_KEY_HEADER, &self.api_key)
            .json_body(request)?;
        let response = self.transport.send(http_request).await?;
        let value = parse_google_json(&response)?;
        let parsed: GoogleTtsSynthesisResponse =
            serde_json::from_value(value).map_err(Error::from)?;
        if parsed.audio_content.trim().is_empty() {
            return Err(Error::InvalidResponse(
                "Google TTS synthesis returned empty audioContent".to_string(),
            ));
        }
        Ok(parsed)
    }

    /// Lists voices from the global Google Cloud Text-to-Speech catalog.
    ///
    /// # Errors
    ///
    /// Returns input, transport, or Google provider errors.
    pub async fn list_voices(&self) -> Result<Vec<GoogleTtsVoice>> {
        self.validate()?;
        let request = HttpRequest::new(HttpMethod::Get, self.voices_url())
            .header(GOOGLE_API_KEY_HEADER, &self.api_key)
            .header("Accept", "application/json");
        let response = self.transport.send(request).await?;
        let value = parse_google_json(&response)?;
        #[derive(Deserialize)]
        struct VoicesResponse {
            #[serde(default)]
            voices: Vec<GoogleTtsVoice>,
        }
        let parsed: VoicesResponse = serde_json::from_value(value).map_err(Error::from)?;
        Ok(parsed.voices)
    }
}

fn parse_google_json(response: &sdkwork_open_core::transport::HttpResponse) -> Result<Value> {
    let text = response.text_lossy();
    let value: Result<Value> = serde_json::from_str(&text).map_err(|error| {
        Error::InvalidResponse(format!("Google TTS response is not JSON: {error}"))
    });
    if !(200..300).contains(&response.status) {
        return Err(google_error(&text, response.status));
    }
    let value = value?;
    if let Some(error) = value.get("error") {
        let code = error
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("GOOGLE_TTS_ERROR")
            .to_string();
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Google TTS request failed")
            .to_string();
        return Err(Error::Provider {
            code,
            message,
            status: Some(response.status),
        });
    }
    Ok(value)
}

fn google_error(text: &str, status: u16) -> Error {
    let parsed: Option<Value> = serde_json::from_str(text).ok();
    if let Some(error) = parsed.as_ref().and_then(|value| value.get("error")) {
        let code = error
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("GOOGLE_TTS_HTTP_ERROR")
            .to_string();
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| text.chars().take(512).collect());
        return Error::provider(code, message, Some(status));
    }
    Error::provider(
        "GOOGLE_TTS_HTTP_ERROR",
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
    async fn synthesize_posts_to_project_endpoint() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"audioContent": "cmlmZi1hdWRpbw=="}))
            .expect("response");
        let client = GoogleTtsClient::new("test-project", "test-key", transport.clone());
        let request = GoogleTtsSynthesisRequest::new("hello", "en-US", "en-US-Neural2-F", "MP3");
        let response = client.synthesize(&request).await.expect("synthesis");
        assert_eq!(response.audio_content, "cmlmZi1hdWRpbw==");
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.method, HttpMethod::Post);
        assert_eq!(
            sent.url,
            "https://texttospeech.googleapis.com/v1/projects/test-project/locations/global/text:synthesize"
        );
        assert!(sent.headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case(GOOGLE_API_KEY_HEADER) && value == "test-key"
        }));
        let body: Value =
            serde_json::from_slice(sent.body.as_deref().expect("json body")).expect("json");
        assert_eq!(body["input"]["text"], "hello");
        assert_eq!(body["voice"]["languageCode"], "en-US");
        assert_eq!(body["voice"]["name"], "en-US-Neural2-F");
        assert_eq!(body["audioConfig"]["audioEncoding"], "MP3");
        assert_eq!(body["audioConfig"]["sampleRateHertz"], 24_000);
    }

    #[tokio::test]
    async fn list_voices_gets_global_catalog() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"voices": [{
                "languageCodes": ["en-US"],
                "name": "en-US-Neural2-F",
                "ssmlGender": "FEMALE",
                "naturalSampleRateHertz": 24000
            }]}))
            .expect("response");
        let client = GoogleTtsClient::new("test-project", "test-key", transport.clone());
        let voices = client.list_voices().await.expect("voices");
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].name, "en-US-Neural2-F");
        assert_eq!(voices[0].language_codes, vec!["en-US"]);
        let sent = transport.last_request().expect("request");
        assert_eq!(sent.method, HttpMethod::Get);
        assert_eq!(sent.url, "https://texttospeech.googleapis.com/v1/voices");
        assert!(sent.headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case(GOOGLE_API_KEY_HEADER) && value == "test-key"
        }));
    }

    #[tokio::test]
    async fn custom_origin_replaces_default() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"audioContent": "YXVkaW8="}))
            .expect("response");
        let client = GoogleTtsClient::new("p", "k", transport.clone())
            .with_origin("https://tts.example.test/");
        let request = GoogleTtsSynthesisRequest::new("hello", "en-US", "voice", "LINEAR16");
        client.synthesize(&request).await.expect("synthesis");
        let sent = transport.last_request().expect("request");
        assert!(sent.url.starts_with(
            "https://tts.example.test/v1/projects/p/locations/global/text:synthesize"
        ));
    }

    #[tokio::test]
    async fn provider_error_preserves_google_status_and_message() {
        let transport = Arc::new(MockTransport::new());
        let body = serde_json::to_vec(&json!({"error": {
            "code": 400,
            "message": "Invalid voice",
            "status": "INVALID_ARGUMENT"
        }}))
        .expect("json");
        transport.push_response(400, body, "application/json");
        let client = GoogleTtsClient::new("test-project", "test-key", transport.clone());
        let request = GoogleTtsSynthesisRequest::new("hello", "en-US", "missing", "MP3");
        let error = client
            .synthesize(&request)
            .await
            .expect_err("provider error");
        assert!(matches!(
            &error,
            Error::Provider { code, .. } if code == "INVALID_ARGUMENT"
        ));
        if let Error::Provider { message, .. } = error {
            assert!(message.contains("Invalid voice"));
        }
    }
}

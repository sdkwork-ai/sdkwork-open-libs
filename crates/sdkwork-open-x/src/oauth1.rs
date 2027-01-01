//! X OAuth 1.0a request signing and media upload client.

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, Mac as _};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use sdkwork_open_core::{
    Error, HttpMethod, HttpRequest, HttpTransport, MultipartForm, Result, generate_nonce,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha1::Sha1;

const OAUTH_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Percent-encodes a value according to RFC 3986.
#[must_use]
pub fn oauth_percent_encode(value: &str) -> String {
    utf8_percent_encode(value, OAUTH_ENCODE_SET).to_string()
}

/// OAuth 1.0a user-context credentials (consumer + access token).
#[derive(Clone)]
pub struct XOAuth1Credentials {
    /// API key / consumer key.
    pub consumer_key: String,
    /// API secret / consumer secret.
    pub consumer_secret: String,
    /// Access token.
    pub access_token: String,
    /// Access token secret.
    pub access_token_secret: String,
}

impl fmt::Debug for XOAuth1Credentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("XOAuth1Credentials")
            .field("consumer_key", &self.consumer_key)
            .field("access_token", &self.access_token)
            .finish_non_exhaustive()
    }
}

impl XOAuth1Credentials {
    /// Creates OAuth 1.0a credentials.
    #[must_use]
    pub fn new(
        consumer_key: impl Into<String>,
        consumer_secret: impl Into<String>,
        access_token: impl Into<String>,
        access_token_secret: impl Into<String>,
    ) -> Self {
        Self {
            consumer_key: consumer_key.into(),
            consumer_secret: consumer_secret.into(),
            access_token: access_token.into(),
            access_token_secret: access_token_secret.into(),
        }
    }

    /// Builds an OAuth 1.0a `Authorization` header.
    ///
    /// `url` may include a query string; `form_params` are additional form/query parameters.
    ///
    /// # Errors
    ///
    /// Returns crypto or clock errors.
    pub fn authorization_header(
        &self,
        method: &str,
        url: &str,
        form_params: &[(String, String)],
        timestamp: Option<i64>,
        nonce: Option<&str>,
    ) -> Result<String> {
        let (base_url, query_string) = url.split_once('?').unwrap_or((url, ""));
        let timestamp = match timestamp {
            Some(value) => value,
            None => i64::try_from(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|error| Error::Crypto(error.to_string()))?
                    .as_secs(),
            )
            .map_err(|_| Error::Crypto("system time out of range".to_string()))?,
        };
        let nonce = nonce
            .map(str::to_string)
            .unwrap_or_else(|| generate_nonce(32));
        let mut params: Vec<(String, String)> = Vec::new();
        if !query_string.is_empty() {
            params.extend(url::form_urlencoded::parse(query_string.as_bytes()).into_owned());
        }
        params.extend(form_params.iter().cloned());
        params.extend([
            ("oauth_consumer_key".to_string(), self.consumer_key.clone()),
            ("oauth_nonce".to_string(), nonce.clone()),
            (
                "oauth_signature_method".to_string(),
                "HMAC-SHA1".to_string(),
            ),
            ("oauth_timestamp".to_string(), timestamp.to_string()),
            ("oauth_token".to_string(), self.access_token.clone()),
            ("oauth_version".to_string(), "1.0".to_string()),
        ]);
        let mut encoded: Vec<(String, String)> = params
            .iter()
            .map(|(key, value)| (oauth_percent_encode(key), oauth_percent_encode(value)))
            .collect();
        encoded.sort();
        let parameter_string = encoded
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join("&");
        let base_string = format!(
            "{}&{}&{}",
            method.to_ascii_uppercase(),
            oauth_percent_encode(base_url),
            oauth_percent_encode(&parameter_string)
        );
        let signing_key = format!(
            "{}&{}",
            oauth_percent_encode(&self.consumer_secret),
            oauth_percent_encode(&self.access_token_secret)
        );
        let mut mac = Hmac::<Sha1>::new_from_slice(signing_key.as_bytes())
            .map_err(|error| Error::Crypto(error.to_string()))?;
        mac.update(base_string.as_bytes());
        let signature = STANDARD.encode(mac.finalize().into_bytes());
        let header_params = [
            ("oauth_consumer_key", self.consumer_key.clone()),
            ("oauth_nonce", nonce),
            ("oauth_signature", signature),
            ("oauth_signature_method", "HMAC-SHA1".to_string()),
            ("oauth_timestamp", timestamp.to_string()),
            ("oauth_token", self.access_token.clone()),
            ("oauth_version", "1.0".to_string()),
        ];
        let header = header_params
            .iter()
            .map(|(key, value)| format!("{key}=\"{}\"", oauth_percent_encode(value)))
            .collect::<Vec<_>>()
            .join(", ");
        Ok(format!("OAuth {header}"))
    }
}

/// OAuth 1.0a HTTP client for legacy X endpoints (notably media upload).
#[derive(Clone)]
pub struct XOAuth1Client {
    credentials: XOAuth1Credentials,
    transport: Arc<dyn HttpTransport>,
}

impl XOAuth1Client {
    /// Creates an OAuth 1.0a client.
    #[must_use]
    pub fn new(credentials: XOAuth1Credentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            transport,
        }
    }

    /// Calls an OAuth 1.0a JSON endpoint with a form-urlencoded body.
    pub async fn post_form_json<T: DeserializeOwned>(
        &self,
        url: &str,
        fields: &[(String, String)],
    ) -> Result<T> {
        let authorization = self
            .credentials
            .authorization_header("POST", url, fields, None, None)?;
        let body = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields.iter())
            .finish();
        let request = HttpRequest::new(HttpMethod::Post, url)
            .header("Authorization", authorization)
            .header("Accept", "application/json")
            .raw_body(body.into_bytes(), "application/x-www-form-urlencoded");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text)
            .map_err(|error| Error::InvalidResponse(format!("X response is not JSON: {error}")))?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: text.chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Uploads media through the legacy media upload endpoint with OAuth 1.0a.
    ///
    /// `media_category` is required for videos (for example `tweet_video`).
    pub async fn upload_media(
        &self,
        filename: &str,
        content_type: &str,
        data: impl Into<Vec<u8>>,
        media_category: Option<&str>,
    ) -> Result<Value> {
        let url = "https://upload.twitter.com/1.1/media/upload.json";
        let authorization = self
            .credentials
            .authorization_header("POST", url, &[], None, None)?;
        let mut form = MultipartForm::new().file("media", filename, content_type, data);
        if let Some(category) = media_category {
            form = form.field("media_category", category);
        }
        let (content_type, body) = form.build();
        let request = HttpRequest::new(HttpMethod::Post, url)
            .header("Authorization", authorization)
            .header("Accept", "application/json")
            .raw_body(body, &content_type);
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("X media response is not JSON: {error}"))
        })?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: text.chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        Ok(value)
    }
}

//! JSON request executor shared by every WeChat domain client.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::Arc;
use url::Url;

use crate::config::WechatConfig;
use crate::error::{Error, Result};
use crate::multipart::MultipartForm;
use crate::query::Query;
use crate::token::AccessTokenProvider;
use crate::transport::{HttpMethod, HttpRequest, HttpResponse, WechatTransport};

/// Executes WeChat JSON and binary APIs with optional automatic access-token injection.
#[derive(Clone)]
pub struct WechatApi {
    transport: Arc<dyn WechatTransport>,
    base_url: String,
    token_provider: Option<Arc<dyn AccessTokenProvider>>,
    token_retry_limit: u32,
}

impl std::fmt::Debug for WechatApi {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WechatApi")
            .field("base_url", &self.base_url)
            .field("has_token_provider", &self.token_provider.is_some())
            .field("token_retry_limit", &self.token_retry_limit)
            .finish_non_exhaustive()
    }
}

impl WechatApi {
    /// Creates an executor without an access-token provider (token endpoints only).
    #[must_use]
    pub fn new(transport: Arc<dyn WechatTransport>, base_url: impl Into<String>) -> Self {
        Self {
            transport,
            base_url: base_url.into(),
            token_provider: None,
            token_retry_limit: 1,
        }
    }

    /// Creates an executor that injects tokens from `token_provider`.
    #[must_use]
    pub fn with_token(
        transport: Arc<dyn WechatTransport>,
        base_url: impl Into<String>,
        token_provider: Arc<dyn AccessTokenProvider>,
    ) -> Self {
        Self {
            transport,
            base_url: base_url.into(),
            token_provider: Some(token_provider),
            token_retry_limit: 1,
        }
    }

    /// Creates an executor from configuration and an optional token provider.
    #[must_use]
    pub fn with_config(
        transport: Arc<dyn WechatTransport>,
        config: WechatConfig,
        token_provider: Option<Arc<dyn AccessTokenProvider>>,
    ) -> Self {
        Self {
            transport,
            base_url: config.base_url,
            token_provider,
            token_retry_limit: config.token_retry_limit,
        }
    }

    /// Replaces the access-token provider.
    #[must_use]
    pub fn with_token_provider(mut self, token_provider: Arc<dyn AccessTokenProvider>) -> Self {
        self.token_provider = Some(token_provider);
        self
    }

    /// Returns the configured API origin.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Returns the configured transport.
    #[must_use]
    pub fn transport(&self) -> Arc<dyn WechatTransport> {
        self.transport.clone()
    }

    /// Returns the configured token provider, when present.
    #[must_use]
    pub fn token_provider(&self) -> Option<Arc<dyn AccessTokenProvider>> {
        self.token_provider.clone()
    }

    /// Performs an authenticated GET returning decoded JSON.
    pub async fn get<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        let response = self
            .send_with_token(HttpMethod::Get, path, query, None, None)
            .await?;
        Self::parse_json(response)
    }

    /// Performs an authenticated GET and discards the success payload.
    pub async fn get_ack(&self, path: &str, query: Query) -> Result<()> {
        let _: Value = self.get(path, query).await?;
        Ok(())
    }

    /// Performs an authenticated JSON POST returning decoded JSON.
    pub async fn post<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<T> {
        let bytes = serde_json::to_vec(body)?;
        let response = self
            .send_with_token(
                HttpMethod::Post,
                path,
                query,
                Some(bytes),
                Some("application/json"),
            )
            .await?;
        Self::parse_json(response)
    }

    /// Performs an authenticated JSON POST and discards the success payload.
    pub async fn post_ack<B: Serialize + ?Sized>(
        &self,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<()> {
        let _: Value = self.post(path, query, body).await?;
        Ok(())
    }

    /// Performs an authenticated POST without a body.
    pub async fn post_empty<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        let response = self
            .send_with_token(HttpMethod::Post, path, query, None, None)
            .await?;
        Self::parse_json(response)
    }

    /// Performs an authenticated GET and returns the raw binary response.
    pub async fn get_binary(&self, path: &str, query: Query) -> Result<Vec<u8>> {
        let response = self
            .send_with_token(HttpMethod::Get, path, query, None, None)
            .await?;
        Self::parse_binary(response)
    }

    /// Performs an authenticated JSON POST and returns the raw binary response.
    pub async fn post_binary<B: Serialize + ?Sized>(
        &self,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<Vec<u8>> {
        let bytes = serde_json::to_vec(body)?;
        let response = self
            .send_with_token(
                HttpMethod::Post,
                path,
                query,
                Some(bytes),
                Some("application/json"),
            )
            .await?;
        Self::parse_binary(response)
    }

    /// Performs an authenticated multipart POST returning decoded JSON.
    pub async fn post_multipart<T: DeserializeOwned>(
        &self,
        path: &str,
        query: Query,
        form: &MultipartForm,
    ) -> Result<T> {
        let (content_type, body) = form.build();
        let response = self
            .send_with_token(
                HttpMethod::Post,
                path,
                query,
                Some(body),
                Some(&content_type),
            )
            .await?;
        Self::parse_json(response)
    }

    /// Performs an authenticated multipart POST returning raw bytes.
    pub async fn post_multipart_binary(
        &self,
        path: &str,
        query: Query,
        form: &MultipartForm,
    ) -> Result<Vec<u8>> {
        let (content_type, body) = form.build();
        let response = self
            .send_with_token(
                HttpMethod::Post,
                path,
                query,
                Some(body),
                Some(&content_type),
            )
            .await?;
        Self::parse_binary(response)
    }

    /// Performs an unauthenticated GET and returns the raw binary response.
    pub async fn get_no_token_binary(&self, path: &str, query: Query) -> Result<Vec<u8>> {
        let response = self
            .send_once(HttpMethod::Get, path, &query, None, None)
            .await?;
        Self::parse_binary(response)
    }

    /// Performs an unauthenticated GET returning decoded JSON.
    pub async fn get_no_token<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        let response = self
            .send_once(HttpMethod::Get, path, &query, None, None)
            .await?;
        Self::parse_json(response)
    }

    /// Performs an unauthenticated JSON POST returning decoded JSON.
    pub async fn post_no_token<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<T> {
        let bytes = serde_json::to_vec(body)?;
        let response = self
            .send_once(
                HttpMethod::Post,
                path,
                &query,
                Some(bytes),
                Some("application/json"),
            )
            .await?;
        Self::parse_json(response)
    }

    /// Generic authenticated JSON call for catalog endpoints without a typed wrapper.
    ///
    /// `body` is serialized as JSON when present; GET requests should pass `None`.
    pub async fn request_json<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path: &str,
        query: Query,
        body: Option<&Value>,
    ) -> Result<T> {
        let bytes = body.map(serde_json::to_vec).transpose()?;
        let content_type = if body.is_some() {
            Some("application/json")
        } else {
            None
        };
        let response = self
            .send_with_token(method, path, query, bytes, content_type)
            .await?;
        Self::parse_json(response)
    }

    async fn send_with_token(
        &self,
        method: HttpMethod,
        path: &str,
        query: Query,
        body: Option<Vec<u8>>,
        content_type: Option<&str>,
    ) -> Result<HttpResponse> {
        let provider = self
            .token_provider
            .as_ref()
            .ok_or_else(|| Error::Token("access token provider is not configured".to_string()))?
            .clone();
        let mut retries = 0;
        loop {
            let token = provider.access_token().await?;
            let request_query = query.clone().push("access_token", token.value.clone());
            match self
                .send_once(method, path, &request_query, body.clone(), content_type)
                .await
            {
                Ok(response) => return Ok(response),
                Err(error) if error.is_token_invalid() && retries < self.token_retry_limit => {
                    provider.invalidate(&token.value).await;
                    retries += 1;
                }
                Err(error) => return Err(error),
            }
        }
    }

    async fn send_once(
        &self,
        method: HttpMethod,
        path: &str,
        query: &Query,
        body: Option<Vec<u8>>,
        content_type: Option<&str>,
    ) -> Result<HttpResponse> {
        let mut url = Url::parse(&format!(
            "{}{}",
            self.base_url.trim_end_matches('/'),
            normalize_path(path)
        ))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query.pairs() {
                pairs.append_pair(key, value);
            }
        }
        let mut request =
            HttpRequest::new(method, url.to_string()).header("Accept", "application/json");
        if let Some(body) = body {
            request.body = Some(body);
        }
        if let Some(content_type) = content_type {
            request
                .headers
                .push(("Content-Type".to_string(), content_type.to_string()));
        }
        let response = self.transport.send(request).await?;
        Self::ensure_success(&response)?;
        Ok(response)
    }

    fn ensure_success(response: &HttpResponse) -> Result<()> {
        if let Some((errcode, errmsg)) = extract_api_error(&response.body) {
            if errcode != 0 {
                return Err(Error::Api { errcode, errmsg });
            }
        }
        if !(200..300).contains(&response.status) {
            return Err(Error::HttpStatus {
                status: response.status,
                body: truncate(&response.text_lossy(), 512),
            });
        }
        Ok(())
    }

    fn parse_json<T: DeserializeOwned>(response: HttpResponse) -> Result<T> {
        if !(200..300).contains(&response.status) {
            return Err(Error::HttpStatus {
                status: response.status,
                body: truncate(&response.text_lossy(), 512),
            });
        }
        if response.body.is_empty() {
            return serde_json::from_str::<T>("{}")
                .map_err(|error| Error::InvalidResponse(format!("empty JSON response: {error}")));
        }
        serde_json::from_slice(&response.body)
            .map_err(|error| Error::InvalidResponse(format!("failed to decode JSON body: {error}")))
    }

    fn parse_binary(response: HttpResponse) -> Result<Vec<u8>> {
        if !(200..300).contains(&response.status) {
            return Err(Error::HttpStatus {
                status: response.status,
                body: truncate(&response.text_lossy(), 512),
            });
        }
        if let Some((errcode, errmsg)) = extract_api_error(&response.body) {
            if errcode != 0 {
                return Err(Error::Api { errcode, errmsg });
            }
            return Err(Error::InvalidResponse(
                "expected binary response but received a JSON envelope".to_string(),
            ));
        }
        Ok(response.body)
    }
}

fn normalize_path(path: &str) -> String {
    if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    }
}

fn extract_api_error(body: &[u8]) -> Option<(i64, String)> {
    let value = serde_json::from_slice::<Value>(body).ok()?;
    let object = value.as_object()?;
    let errcode = object.get("errcode")?;
    let code = errcode
        .as_i64()
        .or_else(|| errcode.as_str().and_then(|text| text.parse::<i64>().ok()))?;
    let message = object
        .get("errmsg")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    Some((code, message))
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut truncated: String = text.chars().take(max_chars).collect();
        truncated.push_str("...");
        truncated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_api_error_reads_numeric_errcode() {
        let parsed = extract_api_error(br#"{"errcode":40001,"errmsg":"invalid credential"}"#);
        assert_eq!(parsed, Some((40001, "invalid credential".to_string())));
    }

    #[test]
    fn extract_api_error_ignores_non_envelope_json() {
        assert!(extract_api_error(br#"{"openid":"demo"}"#).is_none());
    }

    #[test]
    fn truncate_keeps_short_text() {
        assert_eq!(truncate("abc", 8), "abc");
        assert_eq!(truncate("abcdefghij", 4), "abcd...");
    }
}

//! Generic authenticated Google REST API client.

use std::fmt;
use std::sync::Arc;

use sdkwork_open_core::{
    AccessTokenProvider, Error, HttpMethod, HttpRequest, HttpTransport, Query, Result,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::service_account::{GoogleServiceAccount, GoogleServiceAccountTokenProvider};

/// Generic Google API client with a configurable base URL and token provider.
#[derive(Clone)]
pub struct GoogleApiClient {
    transport: Arc<dyn HttpTransport>,
    base_url: String,
    token_provider: Option<Arc<dyn AccessTokenProvider>>,
    api_key: Option<String>,
}

impl fmt::Debug for GoogleApiClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GoogleApiClient")
            .field("base_url", &self.base_url)
            .field("has_token_provider", &self.token_provider.is_some())
            .field("has_api_key", &self.api_key.is_some())
            .finish_non_exhaustive()
    }
}

impl GoogleApiClient {
    /// Creates a client without authentication (for public APIs).
    #[must_use]
    pub fn new(base_url: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            transport,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token_provider: None,
            api_key: None,
        }
    }

    /// Creates a client with an explicit token provider.
    #[must_use]
    pub fn with_token_provider(
        base_url: impl Into<String>,
        token_provider: Arc<dyn AccessTokenProvider>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            transport,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token_provider: Some(token_provider),
            api_key: None,
        }
    }

    /// Creates a client authenticated by a Google service account.
    pub fn with_service_account(
        base_url: impl Into<String>,
        account: GoogleServiceAccount,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let provider = Arc::new(GoogleServiceAccountTokenProvider::new(
            account,
            transport.clone(),
        ));
        Self::with_token_provider(base_url, provider, transport)
    }

    /// Sets an API key query parameter.
    #[must_use]
    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Returns the base URL.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    async fn send<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path: &str,
        mut query: Query,
        body: Option<&Value>,
    ) -> Result<T> {
        if let Some(api_key) = &self.api_key {
            query = query.push("key", api_key.clone());
        }
        let mut url = url::Url::parse(&format!("{}{}", self.base_url, path))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query.pairs() {
                pairs.append_pair(key, value);
            }
        }
        let mut request =
            HttpRequest::new(method, url.to_string()).header("Accept", "application/json");
        if let Some(provider) = &self.token_provider {
            let token = provider.access_token().await?;
            request = request.header("Authorization", format!("Bearer {}", token.value));
        }
        if let Some(body) = body {
            request = request.json_body(body)?;
        }
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Google API response is not JSON: {error}"))
        })?;
        if !(200..300).contains(&response.status) {
            let error = value.get("error");
            let code = error
                .and_then(|error| error.get("status"))
                .and_then(Value::as_str)
                .or_else(|| error.and_then(Value::as_str))
                .unwrap_or("HTTP_ERROR")
                .to_string();
            let message = error
                .and_then(|error| error.get("message"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| text.chars().take(512).collect());
            return Err(Error::Provider {
                code,
                message,
                status: Some(response.status),
            });
        }
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Calls any Google API GET endpoint.
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        self.send(HttpMethod::Get, path, query, None).await
    }

    /// Calls any Google API POST endpoint with a JSON body.
    pub async fn post_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<T> {
        let body = serde_json::to_value(body)?;
        self.send(HttpMethod::Post, path, query, Some(&body)).await
    }

    /// Calls any Google API DELETE endpoint.
    pub async fn delete_json<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        self.send(HttpMethod::Delete, path, query, None).await
    }
}

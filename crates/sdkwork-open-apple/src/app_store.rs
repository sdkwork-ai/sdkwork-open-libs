//! App Store Server API client with ES256 JWT authentication.

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Query, Result};
use serde_json::Value;

use crate::config::AppleKey;
use crate::jwt::AppleJwtSigner;

/// App Store Server API environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppStoreEnvironment {
    /// Production.
    Production,
    /// Sandbox / TestFlight.
    Sandbox,
}

impl AppStoreEnvironment {
    /// Returns the API origin.
    #[must_use]
    pub const fn base_url(self) -> &'static str {
        match self {
            Self::Production => "https://api.storekit.itunes.apple.com",
            Self::Sandbox => "https://api.storekit-sandbox.itunes.apple.com",
        }
    }
}

/// App Store Server API client.
#[derive(Clone)]
pub struct AppStoreServerClient {
    signer: AppleJwtSigner,
    team_id: String,
    bundle_id: String,
    environment: AppStoreEnvironment,
    transport: Arc<dyn HttpTransport>,
}

impl fmt::Debug for AppStoreServerClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppStoreServerClient")
            .field("team_id", &self.team_id)
            .field("bundle_id", &self.bundle_id)
            .field("environment", &self.environment)
            .finish_non_exhaustive()
    }
}

impl AppStoreServerClient {
    /// Creates a client.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the Apple private key cannot be parsed.
    pub fn new(
        key: AppleKey,
        bundle_id: impl Into<String>,
        environment: AppStoreEnvironment,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<Self> {
        let signer = AppleJwtSigner::new(key.key_id.clone(), &key.private_key_pem)?;
        Ok(Self {
            signer,
            team_id: key.team_id,
            bundle_id: bundle_id.into(),
            environment,
            transport,
        })
    }

    fn bearer_token(&self) -> Result<String> {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Crypto(error.to_string()))?
            .as_secs();
        let now = i64::try_from(seconds)
            .map_err(|_| Error::Crypto("system time out of range".to_string()))?;
        let claims = serde_json::json!({
            "iss": self.team_id,
            "iat": now,
            "exp": now.saturating_add(300),
            "aud": "appstoreconnect-v1",
            "bid": self.bundle_id,
        });
        self.signer.sign(&claims)
    }

    async fn get_value(&self, path: &str, query: Query) -> Result<Value> {
        let mut url = url::Url::parse(&format!("{}{}", self.environment.base_url(), path))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query.pairs() {
                pairs.append_pair(key, value);
            }
        }
        let token = self.bearer_token()?;
        let request = HttpRequest::new(HttpMethod::Get, url.to_string())
            .header("Authorization", format!("Bearer {token}"))
            .header("Accept", "application/json");
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("App Store response is not JSON: {error}"))
        })?;
        if !(200..300).contains(&response.status) {
            let code = value
                .get("errorCode")
                .map(|code| match code {
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .unwrap_or_else(|| "HTTP_ERROR".to_string());
            let message = value
                .get("errorMessage")
                .and_then(Value::as_str)
                .unwrap_or("App Store Server API error")
                .to_string();
            return Err(Error::Provider {
                code,
                message,
                status: Some(response.status),
            });
        }
        Ok(value)
    }

    /// Gets transaction information.
    pub async fn get_transaction_info(&self, transaction_id: &str) -> Result<Value> {
        self.get_value(
            &format!("/inApps/v1/transactions/{transaction_id}"),
            Query::new(),
        )
        .await
    }

    /// Gets subscription statuses.
    pub async fn get_subscription_statuses(&self, transaction_id: &str) -> Result<Value> {
        self.get_value(
            &format!("/inApps/v1/subscriptions/{transaction_id}"),
            Query::new(),
        )
        .await
    }

    /// Gets transaction history.
    pub async fn get_transaction_history(
        &self,
        transaction_id: &str,
        query: Query,
    ) -> Result<Value> {
        self.get_value(&format!("/inApps/v2/history/{transaction_id}"), query)
            .await
    }
}

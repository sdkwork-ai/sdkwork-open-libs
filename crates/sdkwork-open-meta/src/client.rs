//! Meta Graph API, Facebook Login, Instagram, and WhatsApp client.

use std::fmt;
use std::sync::Arc;

use hmac::{Hmac, Mac as _};
use sdkwork_open_core::{
    AccessTokenProvider, Error, HttpMethod, HttpRequest, HttpTransport, Query, Result,
    StaticTokenProvider,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::Sha256;
use url::form_urlencoded;

use crate::config::{FACEBOOK_OAUTH_BASE, MetaCredentials};
use crate::models::MetaToken;

/// Meta Graph API client.
#[derive(Clone)]
pub struct MetaClient {
    credentials: MetaCredentials,
    transport: Arc<dyn HttpTransport>,
    token_provider: Option<Arc<dyn AccessTokenProvider>>,
}

impl fmt::Debug for MetaClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MetaClient")
            .field("app_id", &self.credentials.app_id)
            .field("graph_version", &self.credentials.graph_version)
            .field("has_token_provider", &self.token_provider.is_some())
            .finish_non_exhaustive()
    }
}

impl MetaClient {
    /// Creates a client without an access token (OAuth flows only).
    #[must_use]
    pub fn new(credentials: MetaCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            transport,
            token_provider: None,
        }
    }

    /// Creates a client with a static access token.
    #[must_use]
    pub fn with_static_token(
        credentials: MetaCredentials,
        token: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            credentials,
            transport,
            token_provider: Some(Arc::new(StaticTokenProvider::new(token))),
        }
    }

    /// Creates a client with a pluggable token provider.
    #[must_use]
    pub fn with_token_provider(
        credentials: MetaCredentials,
        token_provider: Arc<dyn AccessTokenProvider>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            credentials,
            transport,
            token_provider: Some(token_provider),
        }
    }

    /// Returns the credentials.
    #[must_use]
    pub fn credentials(&self) -> &MetaCredentials {
        &self.credentials
    }

    /// Builds the Facebook Login OAuth dialog URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when `redirect_uri` or `state` is empty.
    pub fn oauth_authorize_url(
        &self,
        redirect_uri: &str,
        state: &str,
        scopes: &[&str],
    ) -> Result<String> {
        if redirect_uri.is_empty() || state.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri and state are required".to_string(),
            ));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("client_id", &self.credentials.app_id);
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("state", state);
        query.append_pair("scope", &scopes.join(","));
        Ok(format!(
            "{FACEBOOK_OAUTH_BASE}/{}/dialog/oauth?{}",
            self.credentials.graph_version,
            query.finish()
        ))
    }

    fn graph_url(&self, path: &str, query: &Query) -> Result<String> {
        let path = path.trim_start_matches('/');
        let mut url = url::Url::parse(&format!(
            "{}/{}/{}",
            self.credentials.graph_base.trim_end_matches('/'),
            self.credentials.graph_version,
            path
        ))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query.pairs() {
                pairs.append_pair(key, value);
            }
        }
        Ok(url.to_string())
    }

    fn appsecret_proof(token: &str, app_secret: &str) -> String {
        match Hmac::<Sha256>::new_from_slice(app_secret.as_bytes()) {
            Ok(mut mac) => {
                mac.update(token.as_bytes());
                hex::encode(mac.finalize().into_bytes())
            }
            Err(_) => String::new(),
        }
    }

    async fn token(&self) -> Result<String> {
        let provider = self.token_provider.as_ref().ok_or_else(|| {
            Error::Token("Meta access token provider is not configured".to_string())
        })?;
        Ok(provider.access_token().await?.value)
    }

    async fn send_value(
        &self,
        method: HttpMethod,
        path: &str,
        query: Query,
        body: Option<&Value>,
    ) -> Result<Value> {
        let url = self.graph_url(path, &query)?;
        let mut request = HttpRequest::new(method, url).header("Accept", "application/json");
        if let Some(body) = body {
            request = request.json_body(body)?;
        }
        self.parse_response(self.transport.send(request).await?)
    }

    async fn send_graph_value(
        &self,
        method: HttpMethod,
        path: &str,
        query: Query,
        body: Option<&Value>,
    ) -> Result<Value> {
        let token = self.token().await?;
        let proof = Self::appsecret_proof(&token, &self.credentials.app_secret);
        let query = query
            .push("access_token", token)
            .push("appsecret_proof", proof);
        self.send_value(method, path, query, body).await
    }

    fn parse_response(&self, response: sdkwork_open_core::HttpResponse) -> Result<Value> {
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Meta response is not JSON: {error}"))
        })?;
        if let Some(error) = value.get("error") {
            let code = error
                .get("code")
                .map(|code| match code {
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .unwrap_or_else(|| "META_ERROR".to_string());
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Meta API error")
                .to_string();
            return Err(Error::Provider {
                code,
                message,
                status: Some(response.status),
            });
        }
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: text.chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        Ok(value)
    }

    /// Calls any Graph API GET endpoint.
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        let value = self
            .send_graph_value(HttpMethod::Get, path, query, None)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Calls any Graph API POST endpoint with a JSON body.
    pub async fn post_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: Query,
        body: &Value,
    ) -> Result<T> {
        let value = self
            .send_graph_value(HttpMethod::Post, path, query, Some(body))
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Calls any Graph API DELETE endpoint.
    pub async fn delete_json<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        let value = self
            .send_graph_value(HttpMethod::Delete, path, query, None)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Exchanges an OAuth authorization code for an access token.
    pub async fn exchange_code(&self, code: &str, redirect_uri: &str) -> Result<MetaToken> {
        let query = Query::new()
            .push("client_id", self.credentials.app_id.clone())
            .push("client_secret", self.credentials.app_secret.clone())
            .push("redirect_uri", redirect_uri.to_string())
            .push("code", code.to_string());
        let value = self
            .send_value(HttpMethod::Get, "oauth/access_token", query, None)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Exchanges a short-lived user token for a long-lived token.
    pub async fn extend_token(&self, short_lived_token: &str) -> Result<MetaToken> {
        let query = Query::new()
            .push("grant_type", "fb_exchange_token")
            .push("client_id", self.credentials.app_id.clone())
            .push("client_secret", self.credentials.app_secret.clone())
            .push("fb_exchange_token", short_lived_token.to_string());
        let value = self
            .send_value(HttpMethod::Get, "oauth/access_token", query, None)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Inspects a token with `debug_token`.
    pub async fn debug_token(&self, input_token: &str) -> Result<Value> {
        self.send_graph_value(
            HttpMethod::Get,
            "debug_token",
            Query::new().push("input_token", input_token.to_string()),
            None,
        )
        .await
    }

    /// Reads the authenticated user.
    pub async fn me(&self, fields: Option<&str>) -> Result<Value> {
        self.send_graph_value(
            HttpMethod::Get,
            "me",
            Query::new().push_opt("fields", fields.map(str::to_string)),
            None,
        )
        .await
    }

    /// Reads any Graph object.
    pub async fn object(&self, object_id: &str, fields: Option<&str>) -> Result<Value> {
        self.send_graph_value(
            HttpMethod::Get,
            object_id,
            Query::new().push_opt("fields", fields.map(str::to_string)),
            None,
        )
        .await
    }

    /// Publishes a post to a Facebook Page feed.
    pub async fn publish_page_post(
        &self,
        page_id: &str,
        message: &str,
        link: Option<&str>,
    ) -> Result<Value> {
        let mut body = serde_json::json!({ "message": message });
        if let Some(link) = link {
            if let Some(object) = body.as_object_mut() {
                object.insert("link".to_string(), Value::String(link.to_string()));
            }
        }
        self.send_graph_value(
            HttpMethod::Post,
            &format!("{page_id}/feed"),
            Query::new(),
            Some(&body),
        )
        .await
    }

    /// Lists a Facebook Page feed.
    pub async fn page_posts(
        &self,
        page_id: &str,
        limit: Option<u32>,
        fields: Option<&str>,
    ) -> Result<Value> {
        let query = Query::new()
            .push_opt("limit", limit.map(|value| value.to_string()))
            .push_opt("fields", fields.map(str::to_string));
        self.send_graph_value(HttpMethod::Get, &format!("{page_id}/posts"), query, None)
            .await
    }

    /// Lists Instagram media for an Instagram business account.
    pub async fn instagram_media(
        &self,
        ig_user_id: &str,
        limit: Option<u32>,
        fields: Option<&str>,
    ) -> Result<Value> {
        let query = Query::new()
            .push_opt("limit", limit.map(|value| value.to_string()))
            .push_opt("fields", fields.map(str::to_string));
        self.send_graph_value(HttpMethod::Get, &format!("{ig_user_id}/media"), query, None)
            .await
    }

    /// Creates an Instagram media container.
    pub async fn create_instagram_container(
        &self,
        ig_user_id: &str,
        image_url: &str,
        caption: Option<&str>,
    ) -> Result<Value> {
        let mut body = serde_json::json!({ "image_url": image_url });
        if let Some(caption) = caption {
            if let Some(object) = body.as_object_mut() {
                object.insert("caption".to_string(), Value::String(caption.to_string()));
            }
        }
        self.send_graph_value(
            HttpMethod::Post,
            &format!("{ig_user_id}/media"),
            Query::new(),
            Some(&body),
        )
        .await
    }

    /// Publishes an Instagram media container.
    pub async fn publish_instagram_media(
        &self,
        ig_user_id: &str,
        creation_id: &str,
    ) -> Result<Value> {
        let body = serde_json::json!({ "creation_id": creation_id });
        self.send_graph_value(
            HttpMethod::Post,
            &format!("{ig_user_id}/media_publish"),
            Query::new(),
            Some(&body),
        )
        .await
    }

    /// Sends a WhatsApp Cloud API text message.
    pub async fn whatsapp_send_text(
        &self,
        phone_number_id: &str,
        to: &str,
        text: &str,
    ) -> Result<Value> {
        let body = serde_json::json!({
            "messaging_product": "whatsapp",
            "recipient_type": "individual",
            "to": to,
            "type": "text",
            "text": { "body": text },
        });
        self.send_graph_value(
            HttpMethod::Post,
            &format!("{phone_number_id}/messages"),
            Query::new(),
            Some(&body),
        )
        .await
    }

    /// Sends a WhatsApp Cloud API template message.
    pub async fn whatsapp_send_template(
        &self,
        phone_number_id: &str,
        to: &str,
        template_name: &str,
        language_code: &str,
        components: Option<Value>,
    ) -> Result<Value> {
        let mut template = serde_json::json!({
            "name": template_name,
            "language": { "code": language_code },
        });
        if let (Some(components), Some(object)) = (components, template.as_object_mut()) {
            object.insert("components".to_string(), components);
        }
        let body = serde_json::json!({
            "messaging_product": "whatsapp",
            "to": to,
            "type": "template",
            "template": template,
        });
        self.send_graph_value(
            HttpMethod::Post,
            &format!("{phone_number_id}/messages"),
            Query::new(),
            Some(&body),
        )
        .await
    }
}

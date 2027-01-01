//! X API v2 authenticated client.

use std::fmt;
use std::sync::Arc;

use sdkwork_open_core::{
    AccessTokenProvider, Error, HttpMethod, HttpRequest, HttpTransport, Query, Result,
    StaticTokenProvider,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::models::{CreateTweetRequest, XEnvelope, XTweet, XUser};

/// X API v2 client.
#[derive(Clone)]
pub struct XClient {
    transport: Arc<dyn HttpTransport>,
    base_url: String,
    token_provider: Arc<dyn AccessTokenProvider>,
}

impl fmt::Debug for XClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("XClient")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl XClient {
    /// Creates an app-only client using an app bearer token.
    #[must_use]
    pub fn app_only(bearer_token: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            transport,
            base_url: "https://api.x.com/2".to_string(),
            token_provider: Arc::new(StaticTokenProvider::new(bearer_token)),
        }
    }

    /// Creates a user-context client with a static OAuth2 access token.
    #[must_use]
    pub fn user(access_token: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            transport,
            base_url: "https://api.x.com/2".to_string(),
            token_provider: Arc::new(StaticTokenProvider::new(access_token)),
        }
    }

    /// Creates a client with a pluggable token provider.
    #[must_use]
    pub fn with_token_provider(
        token_provider: Arc<dyn AccessTokenProvider>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            transport,
            base_url: "https://api.x.com/2".to_string(),
            token_provider,
        }
    }

    /// Replaces the API base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    /// Returns the API base URL.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    async fn send_json<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path: &str,
        query: Query,
        body: Option<&Value>,
    ) -> Result<T> {
        let mut url = url::Url::parse(&format!("{}{}", self.base_url, path))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query.pairs() {
                pairs.append_pair(key, value);
            }
        }
        let token = self.token_provider.access_token().await?;
        let mut request = HttpRequest::new(method, url.to_string())
            .header("Authorization", format!("Bearer {}", token.value))
            .header("Accept", "application/json");
        if let Some(body) = body {
            request = request.json_body(body)?;
        }
        let response = self.transport.send(request).await?;
        let text = response.text_lossy();
        let value: Value = serde_json::from_str(&text)
            .map_err(|error| Error::InvalidResponse(format!("X response is not JSON: {error}")))?;
        if !(200..300).contains(&response.status) {
            let code = value
                .get("type")
                .or_else(|| value.get("title"))
                .and_then(Value::as_str)
                .unwrap_or("HTTP_ERROR")
                .to_string();
            let message = value
                .get("detail")
                .or_else(|| value.get("title"))
                .and_then(Value::as_str)
                .or_else(|| {
                    value
                        .get("errors")
                        .and_then(Value::as_array)
                        .and_then(|errors| errors.first())
                        .and_then(|error| error.get("message"))
                        .and_then(Value::as_str)
                })
                .unwrap_or("X API error")
                .to_string();
            return Err(Error::Provider {
                code,
                message,
                status: Some(response.status),
            });
        }
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Calls any X API v2 GET endpoint.
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        self.send_json(HttpMethod::Get, path, query, None).await
    }

    /// Calls any X API v2 POST endpoint with a JSON body.
    pub async fn post_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<T> {
        let body = serde_json::to_value(body)?;
        self.send_json(HttpMethod::Post, path, query, Some(&body))
            .await
    }

    /// Calls any X API v2 DELETE endpoint.
    pub async fn delete_json<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        self.send_json(HttpMethod::Delete, path, query, None).await
    }

    /// Creates a tweet.
    pub async fn create_tweet(&self, request: &CreateTweetRequest) -> Result<XEnvelope<Value>> {
        self.post_json("/tweets", Query::new(), request).await
    }

    /// Deletes a tweet.
    pub async fn delete_tweet(&self, id: &str) -> Result<XEnvelope<Value>> {
        self.delete_json(&format!("/tweets/{id}"), Query::new())
            .await
    }

    /// Reads a tweet.
    pub async fn get_tweet(
        &self,
        id: &str,
        tweet_fields: Option<&str>,
    ) -> Result<XEnvelope<XTweet>> {
        let query = Query::new().push_opt("tweet.fields", tweet_fields.map(str::to_string));
        self.get_json(&format!("/tweets/{id}"), query).await
    }

    /// Searches recent tweets.
    pub async fn search_recent_tweets(
        &self,
        query_text: &str,
        max_results: Option<u32>,
        tweet_fields: Option<&str>,
    ) -> Result<XEnvelope<Vec<XTweet>>> {
        let query = Query::new()
            .push("query", query_text.to_string())
            .push_opt("max_results", max_results.map(|value| value.to_string()))
            .push_opt("tweet.fields", tweet_fields.map(str::to_string));
        self.get_json("/tweets/search/recent", query).await
    }

    /// Reads a user by username.
    pub async fn get_user_by_username(
        &self,
        username: &str,
        user_fields: Option<&str>,
    ) -> Result<XEnvelope<XUser>> {
        let query = Query::new().push_opt("user.fields", user_fields.map(str::to_string));
        self.get_json(&format!("/users/by/username/{username}"), query)
            .await
    }

    /// Reads a user by id.
    pub async fn get_user_by_id(
        &self,
        id: &str,
        user_fields: Option<&str>,
    ) -> Result<XEnvelope<XUser>> {
        let query = Query::new().push_opt("user.fields", user_fields.map(str::to_string));
        self.get_json(&format!("/users/{id}"), query).await
    }

    /// Reads the authenticated user.
    pub async fn get_me(&self, user_fields: Option<&str>) -> Result<XEnvelope<XUser>> {
        let query = Query::new().push_opt("user.fields", user_fields.map(str::to_string));
        self.get_json("/users/me", query).await
    }

    /// Lists a user's tweets.
    pub async fn get_user_tweets(
        &self,
        id: &str,
        max_results: Option<u32>,
        tweet_fields: Option<&str>,
    ) -> Result<XEnvelope<Vec<XTweet>>> {
        let query = Query::new()
            .push_opt("max_results", max_results.map(|value| value.to_string()))
            .push_opt("tweet.fields", tweet_fields.map(str::to_string));
        self.get_json(&format!("/users/{id}/tweets"), query).await
    }

    /// Lists followers of a user.
    pub async fn get_followers(
        &self,
        id: &str,
        max_results: Option<u32>,
    ) -> Result<XEnvelope<Vec<XUser>>> {
        let query =
            Query::new().push_opt("max_results", max_results.map(|value| value.to_string()));
        self.get_json(&format!("/users/{id}/followers"), query)
            .await
    }

    /// Lists accounts followed by a user.
    pub async fn get_following(
        &self,
        id: &str,
        max_results: Option<u32>,
    ) -> Result<XEnvelope<Vec<XUser>>> {
        let query =
            Query::new().push_opt("max_results", max_results.map(|value| value.to_string()));
        self.get_json(&format!("/users/{id}/following"), query)
            .await
    }

    /// Follows a user.
    pub async fn follow_user(
        &self,
        user_id: &str,
        target_user_id: &str,
    ) -> Result<XEnvelope<Value>> {
        self.post_json(
            &format!("/users/{user_id}/following"),
            Query::new(),
            &serde_json::json!({ "target_user_id": target_user_id }),
        )
        .await
    }

    /// Unfollows a user.
    pub async fn unfollow_user(
        &self,
        user_id: &str,
        target_user_id: &str,
    ) -> Result<XEnvelope<Value>> {
        self.delete_json(
            &format!("/users/{user_id}/following/{target_user_id}"),
            Query::new(),
        )
        .await
    }
    /// Likes a tweet.
    pub async fn like_tweet(&self, user_id: &str, tweet_id: &str) -> Result<XEnvelope<Value>> {
        self.post_json(
            &format!("/users/{user_id}/likes"),
            Query::new(),
            &serde_json::json!({ "tweet_id": tweet_id }),
        )
        .await
    }

    /// Removes a like.
    pub async fn unlike_tweet(&self, user_id: &str, tweet_id: &str) -> Result<XEnvelope<Value>> {
        self.delete_json(&format!("/users/{user_id}/likes/{tweet_id}"), Query::new())
            .await
    }

    /// Lists tweets liked by a user.
    pub async fn liked_tweets(
        &self,
        user_id: &str,
        max_results: Option<u32>,
        tweet_fields: Option<&str>,
    ) -> Result<XEnvelope<Vec<XTweet>>> {
        let query = Query::new()
            .push_opt("max_results", max_results.map(|value| value.to_string()))
            .push_opt("tweet.fields", tweet_fields.map(str::to_string));
        self.get_json(&format!("/users/{user_id}/liked_tweets"), query)
            .await
    }

    /// Bookmarks a tweet.
    pub async fn bookmark_tweet(&self, user_id: &str, tweet_id: &str) -> Result<XEnvelope<Value>> {
        self.post_json(
            &format!("/users/{user_id}/bookmarks"),
            Query::new(),
            &serde_json::json!({ "tweet_id": tweet_id }),
        )
        .await
    }

    /// Removes a bookmark.
    pub async fn remove_bookmark(&self, user_id: &str, tweet_id: &str) -> Result<XEnvelope<Value>> {
        self.delete_json(
            &format!("/users/{user_id}/bookmarks/{tweet_id}"),
            Query::new(),
        )
        .await
    }

    /// Lists a user's bookmarks.
    pub async fn bookmarks(
        &self,
        user_id: &str,
        max_results: Option<u32>,
        tweet_fields: Option<&str>,
    ) -> Result<XEnvelope<Vec<XTweet>>> {
        let query = Query::new()
            .push_opt("max_results", max_results.map(|value| value.to_string()))
            .push_opt("tweet.fields", tweet_fields.map(str::to_string));
        self.get_json(&format!("/users/{user_id}/bookmarks"), query)
            .await
    }
}

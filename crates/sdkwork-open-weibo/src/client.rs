//! Weibo OAuth2 and API v2 client.

use std::fmt;
use std::sync::Arc;

use sdkwork_open_core::{
    AccessTokenProvider, Error, HttpMethod, HttpRequest, HttpTransport, Query, Result,
    StaticTokenProvider,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use url::form_urlencoded;

use crate::config::WeiboCredentials;
use crate::models::{
    WeiboComment, WeiboCommentList, WeiboFavorite, WeiboFavoriteList, WeiboOAuthToken, WeiboStatus,
    WeiboUser, WeiboUserList,
};

/// Weibo open-platform client.
#[derive(Clone)]
pub struct WeiboClient {
    credentials: WeiboCredentials,
    transport: Arc<dyn HttpTransport>,
    token_provider: Option<Arc<dyn AccessTokenProvider>>,
}

impl fmt::Debug for WeiboClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WeiboClient")
            .field("base_url", &self.credentials.base_url)
            .field("has_token_provider", &self.token_provider.is_some())
            .finish_non_exhaustive()
    }
}

impl WeiboClient {
    /// Creates a client without a user access token (OAuth flows only).
    #[must_use]
    pub fn new(credentials: WeiboCredentials, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            credentials,
            transport,
            token_provider: None,
        }
    }

    /// Creates a client with a static user access token.
    #[must_use]
    pub fn with_static_token(
        credentials: WeiboCredentials,
        token: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            credentials,
            transport,
            token_provider: Some(Arc::new(StaticTokenProvider::new(token))),
        }
    }

    /// Creates a client with a pluggable access-token provider.
    #[must_use]
    pub fn with_token_provider(
        credentials: WeiboCredentials,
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
    pub fn credentials(&self) -> &WeiboCredentials {
        &self.credentials
    }

    /// Builds the OAuth2 authorization URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when `redirect_uri` or `state` is empty.
    pub fn oauth_authorize_url(
        &self,
        redirect_uri: &str,
        state: &str,
        scope: Option<&str>,
    ) -> Result<String> {
        if redirect_uri.is_empty() || state.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri and state are required".to_string(),
            ));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("client_id", &self.credentials.app_key);
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("response_type", "code");
        query.append_pair("state", state);
        if let Some(scope) = scope {
            query.append_pair("scope", scope);
        }
        Ok(format!(
            "{}/oauth2/authorize?{}",
            self.credentials.base_url.trim_end_matches('/'),
            query.finish()
        ))
    }

    fn oauth_form(&self, grant_type: &str) -> form_urlencoded::Serializer<'static, String> {
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("client_id", &self.credentials.app_key);
        form.append_pair("client_secret", &self.credentials.app_secret);
        form.append_pair("grant_type", grant_type);
        form
    }

    async fn send_form(&self, path: &str, form: String) -> Result<Value> {
        let url = format!(
            "{}{}",
            self.credentials.base_url.trim_end_matches('/'),
            path
        );
        let request = HttpRequest::new(HttpMethod::Post, url)
            .raw_body(form.into_bytes(), "application/x-www-form-urlencoded");
        self.parse_response(self.transport.send(request).await?)
            .await
    }

    async fn parse_response(&self, response: sdkwork_open_core::HttpResponse) -> Result<Value> {
        let text = String::from_utf8_lossy(&response.body).into_owned();
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            Error::InvalidResponse(format!("Weibo response is not JSON: {error}"))
        })?;
        if let Some(object) = value.as_object() {
            if let Some(code) = object.get("error_code").and_then(Value::as_i64) {
                let message = object
                    .get("error")
                    .or_else(|| object.get("error_msg"))
                    .or_else(|| object.get("error_description"))
                    .and_then(Value::as_str)
                    .unwrap_or("Weibo API error")
                    .to_string();
                return Err(Error::Provider {
                    code: code.to_string(),
                    message,
                    status: Some(response.status),
                });
            }
            if let Some(code) = object.get("error").and_then(Value::as_str) {
                let message = object
                    .get("error_description")
                    .and_then(Value::as_str)
                    .unwrap_or("Weibo OAuth error")
                    .to_string();
                return Err(Error::Provider {
                    code: code.to_string(),
                    message,
                    status: Some(response.status),
                });
            }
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

    async fn access_token(&self) -> Result<String> {
        let provider = self.token_provider.as_ref().ok_or_else(|| {
            Error::Token("Weibo access token provider is not configured".to_string())
        })?;
        Ok(provider.access_token().await?.value)
    }

    async fn get_value(&self, path: &str, query: Query) -> Result<Value> {
        let token = self.access_token().await?;
        let query = query.push("access_token", token);
        let url = build_url(&self.credentials.base_url, path, &query)?;
        let request = HttpRequest::new(HttpMethod::Get, url).header("Accept", "application/json");
        self.parse_response(self.transport.send(request).await?)
            .await
    }

    async fn post_form_value(
        &self,
        path: &str,
        query: Query,
        fields: &[(&str, String)],
    ) -> Result<Value> {
        let token = self.access_token().await?;
        let query = query.push("access_token", token);
        let url = build_url(&self.credentials.base_url, path, &query)?;
        let body = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields.iter().map(|(key, value)| (*key, value.as_str())))
            .finish();
        let request = HttpRequest::new(HttpMethod::Post, url)
            .header("Accept", "application/json")
            .raw_body(body.into_bytes(), "application/x-www-form-urlencoded");
        self.parse_response(self.transport.send(request).await?)
            .await
    }

    /// Exchanges an OAuth authorization code for an access token.
    pub async fn exchange_code(&self, code: &str, redirect_uri: &str) -> Result<WeiboOAuthToken> {
        let mut form = self.oauth_form("authorization_code");
        form.append_pair("code", code);
        form.append_pair("redirect_uri", redirect_uri);
        let value = self
            .send_form("/oauth2/access_token", form.finish())
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Refreshes an OAuth token.
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<WeiboOAuthToken> {
        let mut form = self.oauth_form("refresh_token");
        form.append_pair("refresh_token", refresh_token);
        let value = self
            .send_form("/oauth2/access_token", form.finish())
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Revokes an access token.
    pub async fn revoke_token(&self, access_token: &str) -> Result<Value> {
        let url = build_url(
            &self.credentials.base_url,
            "/oauth2/revokeoauth2",
            &Query::new().push("access_token", access_token),
        )?;
        let request = HttpRequest::new(HttpMethod::Post, url);
        self.parse_response(self.transport.send(request).await?)
            .await
    }

    /// Calls any Weibo GET endpoint with an access token.
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        let value = self.get_value(path, query).await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Calls any Weibo form-POST endpoint with an access token.
    pub async fn post_form_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: Query,
        fields: &[(&str, String)],
    ) -> Result<T> {
        let value = self.post_form_value(path, query, fields).await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Verifies the current user and returns the profile.
    pub async fn verify_credentials(&self) -> Result<WeiboUser> {
        let value = self
            .get_value("/2/account/verify_credentials.json", Query::new())
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Reads a user timeline.
    pub async fn user_timeline(
        &self,
        uid: &str,
        count: Option<u32>,
        page: Option<u32>,
    ) -> Result<Vec<WeiboStatus>> {
        let query = Query::new()
            .push("uid", uid.to_string())
            .push_opt("count", count.map(|value| value.to_string()))
            .push_opt("page", page.map(|value| value.to_string()));
        self.get_json("/2/statuses/user_timeline.json", query).await
    }

    /// Reads the authenticated user's home timeline.
    pub async fn home_timeline(
        &self,
        count: Option<u32>,
        page: Option<u32>,
    ) -> Result<Vec<WeiboStatus>> {
        let query = Query::new()
            .push_opt("count", count.map(|value| value.to_string()))
            .push_opt("page", page.map(|value| value.to_string()));
        self.get_json("/2/statuses/home_timeline.json", query).await
    }

    /// Reads the public timeline.
    pub async fn public_timeline(
        &self,
        count: Option<u32>,
        page: Option<u32>,
    ) -> Result<Vec<WeiboStatus>> {
        let query = Query::new()
            .push_opt("count", count.map(|value| value.to_string()))
            .push_opt("page", page.map(|value| value.to_string()));
        self.get_json("/2/statuses/public_timeline.json", query)
            .await
    }

    /// Reads one status.
    pub async fn show_status(&self, id: &str) -> Result<WeiboStatus> {
        self.get_json(
            "/2/statuses/show.json",
            Query::new().push("id", id.to_string()),
        )
        .await
    }

    /// Publishes a text status.
    pub async fn update_status(&self, status: &str) -> Result<WeiboStatus> {
        let fields = [("status", status.to_string())];
        self.post_form_json("/2/statuses/update.json", Query::new(), &fields)
            .await
    }

    /// Reposts a status.
    pub async fn repost_status(&self, id: &str, status: Option<&str>) -> Result<WeiboStatus> {
        let mut fields = vec![("id", id.to_string())];
        if let Some(status) = status {
            fields.push(("status", status.to_string()));
        }
        self.post_form_json("/2/statuses/repost.json", Query::new(), &fields)
            .await
    }

    /// Deletes a status.
    pub async fn destroy_status(&self, id: &str) -> Result<WeiboStatus> {
        let fields = [("id", id.to_string())];
        self.post_form_json("/2/statuses/destroy.json", Query::new(), &fields)
            .await
    }

    /// Reads a user profile.
    pub async fn users_show(&self, uid: &str) -> Result<WeiboUser> {
        self.get_json(
            "/2/users/show.json",
            Query::new().push("uid", uid.to_string()),
        )
        .await
    }

    /// Lists comments for a status.
    pub async fn comments_for_status(
        &self,
        id: &str,
        count: Option<u32>,
        page: Option<u32>,
    ) -> Result<WeiboCommentList> {
        let query = Query::new()
            .push("id", id.to_string())
            .push_opt("count", count.map(|value| value.to_string()))
            .push_opt("page", page.map(|value| value.to_string()));
        self.get_json("/2/comments/show.json", query).await
    }

    /// Creates a comment on a status.
    pub async fn create_comment(&self, id: &str, comment: &str) -> Result<WeiboComment> {
        let fields = [("id", id.to_string()), ("comment", comment.to_string())];
        self.post_form_json("/2/comments/create.json", Query::new(), &fields)
            .await
    }

    /// Deletes a comment.
    pub async fn delete_comment(&self, cid: &str) -> Result<WeiboComment> {
        let fields = [("cid", cid.to_string())];
        self.post_form_json("/2/comments/destroy.json", Query::new(), &fields)
            .await
    }

    /// Replies to a comment.
    pub async fn reply_comment(&self, cid: &str, id: &str, comment: &str) -> Result<WeiboComment> {
        let fields = [
            ("cid", cid.to_string()),
            ("id", id.to_string()),
            ("comment", comment.to_string()),
        ];
        self.post_form_json("/2/comments/reply.json", Query::new(), &fields)
            .await
    }

    /// Deletes a comment reply.
    pub async fn delete_reply_comment(&self, cid: &str) -> Result<WeiboComment> {
        let fields = [("cid", cid.to_string())];
        self.post_form_json("/2/comments/reply_destroy.json", Query::new(), &fields)
            .await
    }

    /// Lists followed users.
    pub async fn friends(
        &self,
        uid: &str,
        count: Option<u32>,
        cursor: Option<i64>,
    ) -> Result<WeiboUserList> {
        let query = Query::new()
            .push("uid", uid.to_string())
            .push_opt("count", count.map(|value| value.to_string()))
            .push_opt("cursor", cursor.map(|value| value.to_string()));
        self.get_json("/2/friendships/friends.json", query).await
    }

    /// Lists followers of a user.
    pub async fn followers(
        &self,
        uid: &str,
        count: Option<u32>,
        cursor: Option<i64>,
    ) -> Result<WeiboUserList> {
        let query = Query::new()
            .push("uid", uid.to_string())
            .push_opt("count", count.map(|value| value.to_string()))
            .push_opt("cursor", cursor.map(|value| value.to_string()));
        self.get_json("/2/friendships/followers.json", query).await
    }

    /// Follows a user.
    pub async fn follow(&self, uid: &str) -> Result<WeiboUser> {
        let fields = [("uid", uid.to_string())];
        self.post_form_json("/2/friendships/create.json", Query::new(), &fields)
            .await
    }

    /// Unfollows a user.
    pub async fn unfollow(&self, uid: &str) -> Result<WeiboUser> {
        let fields = [("uid", uid.to_string())];
        self.post_form_json("/2/friendships/destroy.json", Query::new(), &fields)
            .await
    }

    /// Lists the authenticated user's favorites.
    pub async fn favorites(
        &self,
        count: Option<u32>,
        page: Option<u32>,
    ) -> Result<WeiboFavoriteList> {
        let query = Query::new()
            .push_opt("count", count.map(|value| value.to_string()))
            .push_opt("page", page.map(|value| value.to_string()));
        self.get_json("/2/favorites.json", query).await
    }

    /// Favorites a status.
    pub async fn favorite(&self, id: &str) -> Result<WeiboFavorite> {
        let fields = [("id", id.to_string())];
        self.post_form_json("/2/favorites/create.json", Query::new(), &fields)
            .await
    }

    /// Removes a favorite.
    pub async fn unfavorite(&self, id: &str) -> Result<WeiboFavorite> {
        let fields = [("id", id.to_string())];
        self.post_form_json("/2/favorites/destroy.json", Query::new(), &fields)
            .await
    }

    /// Shortens a long URL.
    pub async fn shorten_url(&self, url_long: &str) -> Result<Value> {
        self.get_json(
            "/2/short_url/shorten.json",
            Query::new().push("url_long", url_long.to_string()),
        )
        .await
    }

    /// Expands a short URL.
    pub async fn expand_url(&self, url_short: &str) -> Result<Value> {
        self.get_json(
            "/2/short_url/expand.json",
            Query::new().push("url_short", url_short.to_string()),
        )
        .await
    }

    /// Reads the API rate-limit status.
    pub async fn rate_limit_status(&self) -> Result<Value> {
        self.get_json("/2/account/rate_limit_status.json", Query::new())
            .await
    }
}

fn build_url(base_url: &str, path: &str, query: &Query) -> Result<String> {
    let mut url = url::Url::parse(&format!("{}{}", base_url.trim_end_matches('/'), path))?;
    if !query.is_empty() {
        let mut pairs = url.query_pairs_mut();
        for (key, value) in query.pairs() {
            pairs.append_pair(key, value);
        }
    }
    Ok(url.to_string())
}

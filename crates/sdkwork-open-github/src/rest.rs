use std::sync::Arc;

use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpResponse, HttpTransport, Result};
use serde::de::DeserializeOwned;

use crate::types::{GitHubApiIssue, GitHubApiRepository, GitHubApiUser};
use crate::{API_BASE, USER_AGENT};

const MAX_PAGES: u32 = 50;

/// GitHub authenticated REST client.
#[derive(Clone)]
pub struct GitHubRestClient {
    transport: Arc<dyn HttpTransport>,
    token: String,
    api_base: String,
}

impl GitHubRestClient {
    /// Creates a client for the public GitHub API.
    #[must_use]
    pub fn new(token: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self::with_api_base(token, API_BASE, transport)
    }

    /// Creates a client for a GitHub Enterprise or test API base.
    #[must_use]
    pub fn with_api_base(
        token: impl Into<String>,
        api_base: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            transport,
            token: token.into(),
            api_base: api_base.into().trim_end_matches('/').to_string(),
        }
    }

    /// Fetches the authenticated GitHub user.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, or response decoding errors.
    pub async fn fetch_current_user(&self) -> Result<GitHubApiUser> {
        let url = format!("{}/user", self.api_base);
        self.get_json(&url).await
    }

    /// Fetches repositories visible to the authenticated user.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, pagination, or response decoding errors.
    pub async fn fetch_repositories(&self) -> Result<Vec<GitHubApiRepository>> {
        let initial = format!("{}/user/repos?per_page=100&sort=updated", self.api_base);
        self.fetch_paginated(&initial).await
    }

    /// Fetches repository issues, excluding pull-request entries.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, pagination, or response decoding errors.
    pub async fn fetch_issues(&self, owner: &str, repo: &str) -> Result<Vec<GitHubApiIssue>> {
        let initial = format!(
            "{}/repos/{owner}/{repo}/issues?per_page=100&state=all",
            self.api_base
        );
        let issues: Vec<GitHubApiIssue> = self.fetch_paginated(&initial).await?;
        Ok(issues
            .into_iter()
            .filter(|issue| issue.number > 0 && !issue.is_pull_request())
            .collect())
    }

    async fn fetch_paginated<T: DeserializeOwned>(&self, initial_url: &str) -> Result<Vec<T>> {
        let mut items: Vec<T> = Vec::new();
        let mut next_url = Some(initial_url.to_string());
        let mut pages = 0_u32;
        while let Some(url) = next_url.take() {
            pages += 1;
            if pages > MAX_PAGES {
                return Err(Error::provider(
                    "GITHUB_PAGINATION",
                    format!("GitHub pagination exceeded {MAX_PAGES} pages for {initial_url}"),
                    None,
                ));
            }
            let response = self.get_response(&url).await?;
            let link = response.header("link").map(str::to_owned);
            let page_items: Vec<T> = decode_json(&response)?;
            items.extend(page_items);
            next_url = parse_next_link(link.as_deref());
        }
        Ok(items)
    }

    async fn get_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let response = self.get_response(url).await?;
        decode_json(&response)
    }

    async fn get_response(&self, url: &str) -> Result<HttpResponse> {
        let request = HttpRequest::new(HttpMethod::Get, url)
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/vnd.github+json")
            .header("Authorization", format!("Bearer {}", self.token));
        let response = self.transport.send(request).await?;
        if response.status == 401 || response.status == 403 {
            return Err(Error::provider(
                "GITHUB_AUTH",
                "GitHub integration token is invalid or lacks required scopes".to_string(),
                Some(response.status),
            ));
        }
        if !(200..300).contains(&response.status) {
            let body = response.text_lossy();
            return Err(Error::provider(
                "GITHUB_HTTP",
                format!("GitHub API returned {}: {body}", response.status),
                Some(response.status),
            ));
        }
        Ok(response)
    }
}

fn decode_json<T: DeserializeOwned>(response: &HttpResponse) -> Result<T> {
    serde_json::from_slice(&response.body)
        .map_err(|error| Error::InvalidResponse(format!("GitHub API response is invalid: {error}")))
}

fn parse_next_link(link_header: Option<&str>) -> Option<String> {
    let header = link_header?;
    for segment in header.split(',') {
        let segment = segment.trim();
        if segment.contains("rel=\"next\"") {
            let start = segment.find('<')? + 1;
            let end = segment.find('>')?;
            return Some(segment[start..end].to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use serde_json::json;

    fn link_response(value: serde_json::Value, link: Option<&str>) -> HttpResponse {
        let mut headers = vec![("Content-Type".to_string(), "application/json".to_string())];
        if let Some(link) = link {
            headers.push(("Link".to_string(), link.to_string()));
        }
        HttpResponse {
            status: 200,
            headers,
            body: serde_json::to_vec(&value).expect("json"),
        }
    }

    #[test]
    fn parse_next_link_extracts_url() {
        let next = parse_next_link(Some(
            "<https://api.github.com/user/repos?page=2>; rel=\"next\", <https://api.github.com/user/repos?page=5>; rel=\"last\"",
        ));
        assert_eq!(
            next.as_deref(),
            Some("https://api.github.com/user/repos?page=2")
        );
    }

    #[tokio::test]
    async fn fetch_current_user_uses_bearer_and_github_accept_header() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({ "id": 7, "login": "octocat" }))
            .expect("response");
        let client = GitHubRestClient::new("token-1", transport.clone());
        let user = client.fetch_current_user().await.expect("user");
        assert_eq!(user.id, 7);
        assert_eq!(user.login, "octocat");
        let request = transport.last_request().expect("request");
        assert_eq!(request.method, HttpMethod::Get);
        assert_eq!(request.url, "https://api.github.com/user");
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer token-1")
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Accept" && value == "application/vnd.github+json")
        );
    }

    #[tokio::test]
    async fn repositories_follow_next_link() {
        let transport = Arc::new(MockTransport::new());
        transport.push_raw(link_response(
            json!([{ "id": 1, "full_name": "a/one", "owner": { "login": "a" }, "private": false }]),
            Some("<https://api.github.com/user/repos?page=2>; rel=\"next\""),
        ));
        transport.push_json(&json!([{ "id": 2, "full_name": "a/two", "owner": { "login": "a" }, "private": true }]))
            .expect("response");
        let client = GitHubRestClient::new("token", transport.clone());
        let repositories = client.fetch_repositories().await.expect("repositories");
        assert_eq!(repositories.len(), 2);
        assert_eq!(repositories[1].full_name, "a/two");
        assert_eq!(transport.requests().len(), 2);
    }

    #[tokio::test]
    async fn issues_exclude_pull_requests_and_zero_numbers() {
        let transport = Arc::new(MockTransport::new());
        transport.push_json(&json!([
            { "id": 1, "number": 1, "title": "issue", "state": "open" },
            { "id": 2, "number": 2, "title": "pr", "state": "open", "pull_request": { "url": "https://api.github.com/pulls/2" } },
            { "id": 3, "number": 0, "title": "zero", "state": "open" }
        ])).expect("response");
        let client = GitHubRestClient::new("token", transport);
        let issues = client.fetch_issues("owner", "repo").await.expect("issues");
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].number, 1);
    }

    #[tokio::test]
    async fn unauthorized_is_reported_as_github_auth_error() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(401, b"{}".to_vec(), "application/json");
        let client = GitHubRestClient::new("token", transport);
        let error = client.fetch_current_user().await.expect_err("error");
        assert!(matches!(error, Error::Provider { code, .. } if code == "GITHUB_AUTH"));
    }
}

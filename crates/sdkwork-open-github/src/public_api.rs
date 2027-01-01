use std::sync::Arc;

use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};

use crate::types::{GitHubApiRelease, GitHubApiRepository};
use crate::{API_BASE, USER_AGENT};

/// GitHub unauthenticated REST client for public repositories.
#[derive(Clone)]
pub struct GitHubPublicApiClient {
    transport: Arc<dyn HttpTransport>,
    api_base: String,
}

impl GitHubPublicApiClient {
    /// Creates a public GitHub API client.
    #[must_use]
    pub fn new(transport: Arc<dyn HttpTransport>) -> Self {
        Self::with_api_base(API_BASE, transport)
    }

    /// Creates a public client for a GitHub Enterprise or test API base.
    #[must_use]
    pub fn with_api_base(api_base: impl Into<String>, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            transport,
            api_base: api_base.into().trim_end_matches('/').to_string(),
        }
    }

    /// Fetches one public repository.
    ///
    /// # Errors
    ///
    /// Returns transport, not-found, rate-limit, HTTP status, or response decoding errors.
    pub async fn fetch_repository(&self, owner: &str, repo: &str) -> Result<GitHubApiRepository> {
        let url = format!("{}/repos/{owner}/{repo}", self.api_base);
        let request = HttpRequest::new(HttpMethod::Get, &url)
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/vnd.github+json");
        let response = self.transport.send(request).await?;
        if response.status == 404 {
            return Err(Error::provider(
                "GITHUB_NOT_FOUND",
                format!("GitHub repository {owner}/{repo} was not found"),
                Some(response.status),
            ));
        }
        if response.status == 403 || response.status == 429 {
            let body = response.text_lossy();
            return Err(Error::provider(
                "GITHUB_RATE_LIMIT",
                format!(
                    "GitHub API rate limit or access denied ({}): {body}",
                    response.status
                ),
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
        serde_json::from_slice(&response.body).map_err(|error| {
            Error::InvalidResponse(format!("GitHub API response is invalid: {error}"))
        })
    }

    /// Fetches the latest public release for a repository.
    ///
    /// # Errors
    ///
    /// Returns transport, not-found, rate-limit, HTTP status, or response decoding errors.
    pub async fn fetch_latest_release(&self, owner: &str, repo: &str) -> Result<GitHubApiRelease> {
        let url = format!("{}/repos/{owner}/{repo}/releases/latest", self.api_base);
        let request = HttpRequest::new(HttpMethod::Get, &url)
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/vnd.github+json");
        let response = self.transport.send(request).await?;
        if response.status == 404 {
            return Err(Error::provider(
                "GITHUB_NOT_FOUND",
                format!("GitHub release for {owner}/{repo} was not found"),
                Some(response.status),
            ));
        }
        if response.status == 403 || response.status == 429 {
            let body = response.text_lossy();
            return Err(Error::provider(
                "GITHUB_RATE_LIMIT",
                format!(
                    "GitHub API rate limit or access denied ({}): {body}",
                    response.status
                ),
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
        serde_json::from_slice(&response.body).map_err(|error| {
            Error::InvalidResponse(format!("GitHub API response is invalid: {error}"))
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use serde_json::json;

    #[tokio::test]
    async fn fetches_public_repository_without_authorization() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({
                "id": 10,
                "full_name": "octo/repo",
                "owner": { "login": "octo" },
                "private": false
            }))
            .expect("response");
        let client = GitHubPublicApiClient::new(transport.clone());
        let repository = client
            .fetch_repository("octo", "repo")
            .await
            .expect("repository");
        assert_eq!(repository.full_name, "octo/repo");
        let request = transport.last_request().expect("request");
        assert_eq!(request.url, "https://api.github.com/repos/octo/repo");
        assert!(
            !request
                .headers
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case("Authorization"))
        );
    }

    #[tokio::test]
    async fn maps_not_found_and_rate_limit() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(404, b"{}".to_vec(), "application/json");
        let client = GitHubPublicApiClient::new(transport.clone());
        let error = client
            .fetch_repository("octo", "missing")
            .await
            .expect_err("error");
        assert!(matches!(error, Error::Provider { code, .. } if code == "GITHUB_NOT_FOUND"));
        transport.push_response(429, b"rate".to_vec(), "application/json");
        let error = client
            .fetch_repository("octo", "repo")
            .await
            .expect_err("error");
        assert!(matches!(error, Error::Provider { code, .. } if code == "GITHUB_RATE_LIMIT"));
    }

    #[tokio::test]
    async fn fetches_latest_public_release() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({
                "tag_name": "v1.2.3",
                "name": "Release",
                "html_url": "https://github.com/octo/repo/releases/tag/v1.2.3"
            }))
            .expect("response");
        let client = GitHubPublicApiClient::new(transport.clone());
        let release = client
            .fetch_latest_release("octo", "repo")
            .await
            .expect("release");
        assert_eq!(release.tag_name.as_deref(), Some("v1.2.3"));
        let request = transport.last_request().expect("request");
        assert_eq!(
            request.url,
            "https://api.github.com/repos/octo/repo/releases/latest"
        );
    }
}

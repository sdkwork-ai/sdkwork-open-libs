//! GitHub REST response models.

use serde::Deserialize;

/// Repository owner returned by GitHub.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubApiOwner {
    /// GitHub login name.
    pub login: String,
}

/// Repository returned by GitHub.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubApiRepository {
    /// Numeric GitHub repository id.
    pub id: i64,
    /// `owner/name` repository full name.
    pub full_name: String,
    /// Repository owner.
    pub owner: GitHubApiOwner,
    /// Optional repository description.
    pub description: Option<String>,
    /// Optional default branch name.
    pub default_branch: Option<String>,
    /// Optional browser URL.
    pub html_url: Option<String>,
    /// Whether the repository is private.
    pub private: bool,
}

/// GitHub user returned by the current-user endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubApiUser {
    /// Numeric GitHub user id.
    pub id: i64,
    /// GitHub login name.
    pub login: String,
}

/// Latest GitHub release summary.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubApiRelease {
    /// Release tag name.
    pub tag_name: Option<String>,
    /// Release display name.
    pub name: Option<String>,
    /// Browser URL for the release.
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubApiPullRequestMarker {
    #[allow(dead_code)]
    url: Option<String>,
}

/// GitHub issue returned by the repository issue endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubApiIssue {
    /// Numeric GitHub issue id.
    pub id: i64,
    /// Repository-local issue number.
    pub number: i64,
    /// Issue title.
    pub title: String,
    /// Issue state (`open` or `closed`).
    pub state: String,
    /// Optional browser URL.
    pub html_url: Option<String>,
    pull_request: Option<GitHubApiPullRequestMarker>,
}

impl GitHubApiIssue {
    /// Returns whether GitHub attached pull-request metadata to this issue.
    #[must_use]
    pub fn is_pull_request(&self) -> bool {
        self.pull_request.is_some()
    }
}

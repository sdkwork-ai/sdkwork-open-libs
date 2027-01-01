//! GitHub repository import protocol helpers.
//!
//! Covers public repository URL parsing, branch lookup, recursive tree listing,
//! raw file content, and the git data sequence needed to create a commit.

use std::sync::Arc;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpResponse, HttpTransport, Result};
use serde_json::{Value, json};

use crate::API_BASE;

/// GitHub REST API version sent by the import client.
pub const API_VERSION: &str = "2022-11-28";
/// Public raw-content host for GitHub repositories.
pub const RAW_SOURCE_BASE: &str = "https://raw.githubusercontent.com";
const MAX_JSON_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// Parsed public GitHub repository URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedGitHubRepo {
    /// Repository owner login.
    pub owner: String,
    /// Repository name.
    pub repo: String,
}

/// One entry in a GitHub git tree response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubTreeEntry {
    /// Git object type (`blob`, `tree`, or `commit`).
    pub entry_type: String,
    /// Repository-relative path.
    pub path: String,
    /// Size in bytes when reported for a blob.
    pub size: Option<u64>,
}

/// One file to include in a GitHub git commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubCommitFile {
    /// Repository-relative file path.
    pub path: String,
    /// UTF-8 file content.
    pub content: String,
}

fn encode_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT).to_string()
}

fn encode_path(path: &str) -> String {
    path.split('/')
        .map(encode_segment)
        .collect::<Vec<_>>()
        .join("/")
}

/// Parses a public HTTPS GitHub repository URL.
///
/// # Errors
///
/// Returns an input error for non-HTTPS or non-GitHub URLs and for paths that
/// do not name exactly an owner and repository.
pub fn parse_repo_url(repo_url: &str) -> Result<ParsedGitHubRepo> {
    let invalid =
        || Error::InvalidInput("only public HTTPS GitHub repository URLs are supported".into());
    let mut trimmed = repo_url.trim();
    if let Some(stripped) = trimmed.strip_suffix(".git") {
        trimmed = stripped;
    }
    let rest = trimmed.strip_prefix("https://").ok_or_else(invalid)?;
    let (host, path) = rest.split_once('/').ok_or_else(invalid)?;
    if !host.eq_ignore_ascii_case("github.com") {
        return Err(invalid());
    }
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() != 2 {
        return Err(invalid());
    }
    Ok(ParsedGitHubRepo {
        owner: segments[0].to_string(),
        repo: segments[1].to_string(),
    })
}

/// Builds the public raw-content URL for one repository file.
#[must_use]
pub fn raw_source_url(owner: &str, repo: &str, branch: &str, path: &str) -> String {
    format!(
        "{RAW_SOURCE_BASE}/{}/{}/{}/{}",
        encode_segment(owner),
        encode_segment(repo),
        encode_segment(branch),
        encode_path(path)
    )
}

/// GitHub repository import client.
#[derive(Clone)]
pub struct GitHubImportClient {
    transport: Arc<dyn HttpTransport>,
    token: Option<String>,
    api_base: String,
    user_agent: String,
}

impl GitHubImportClient {
    /// Creates an import client for the public GitHub API.
    #[must_use]
    pub fn new(
        transport: Arc<dyn HttpTransport>,
        access_token: Option<&str>,
        user_agent: impl Into<String>,
    ) -> Self {
        Self::with_api_base(API_BASE, transport, access_token, user_agent)
    }

    /// Creates an import client for a GitHub Enterprise or test API base.
    #[must_use]
    pub fn with_api_base(
        api_base: impl Into<String>,
        transport: Arc<dyn HttpTransport>,
        access_token: Option<&str>,
        user_agent: impl Into<String>,
    ) -> Self {
        let token = access_token
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        Self {
            transport,
            token,
            api_base: api_base.into().trim_end_matches('/').to_string(),
            user_agent: user_agent.into(),
        }
    }

    fn repo_url(&self, owner: &str, repo: &str, suffix: &str) -> String {
        format!(
            "{}/repos/{}/{}/{}",
            self.api_base,
            encode_segment(owner),
            encode_segment(repo),
            suffix
        )
    }

    async fn send(
        &self,
        method: HttpMethod,
        url: &str,
        body: Option<&Value>,
        accept: &str,
    ) -> Result<HttpResponse> {
        let mut request = HttpRequest::new(method, url)
            .header("Accept", accept)
            .header("X-GitHub-Api-Version", API_VERSION)
            .header("User-Agent", &self.user_agent);
        if let Some(token) = &self.token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(body) = body {
            request = request.json_body(body)?;
        }
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::provider(
                "GITHUB_HTTP",
                format!("GitHub API returned HTTP {}", response.status),
                Some(response.status),
            ));
        }
        Ok(response)
    }

    async fn send_json(
        &self,
        method: HttpMethod,
        url: &str,
        body: Option<&Value>,
    ) -> Result<Value> {
        let response = self
            .send(method, url, body, "application/vnd.github+json")
            .await?;
        if response.body.len() > MAX_JSON_RESPONSE_BYTES {
            return Err(Error::provider(
                "GITHUB_RESPONSE_TOO_LARGE",
                format!("GitHub JSON response exceeds {MAX_JSON_RESPONSE_BYTES} bytes"),
                Some(response.status),
            ));
        }
        serde_json::from_slice(&response.body).map_err(|error| {
            Error::InvalidResponse(format!("invalid GitHub API JSON response: {error}"))
        })
    }

    /// Resolves a branch name to its current commit SHA.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, or response decoding errors.
    pub async fn resolve_branch(&self, owner: &str, repo: &str, branch: &str) -> Result<String> {
        let url = self.repo_url(owner, repo, &format!("branches/{}", encode_segment(branch)));
        let payload = self.send_json(HttpMethod::Get, &url, None).await?;
        payload
            .pointer("/commit/sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                Error::InvalidResponse("GitHub branch response is missing commit.sha".into())
            })
    }

    /// Lists the recursive git tree for one commit/tree SHA.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, or response decoding errors.
    pub async fn list_tree(
        &self,
        owner: &str,
        repo: &str,
        tree_sha: &str,
    ) -> Result<Vec<GitHubTreeEntry>> {
        let url = self.repo_url(
            owner,
            repo,
            &format!("git/trees/{}?recursive=1", encode_segment(tree_sha)),
        );
        let payload = self.send_json(HttpMethod::Get, &url, None).await?;
        let entries = payload
            .get("tree")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|entry| {
                        Some(GitHubTreeEntry {
                            entry_type: entry.get("type")?.as_str()?.to_string(),
                            path: entry.get("path")?.as_str()?.to_string(),
                            size: entry.get("size").and_then(Value::as_u64),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(entries)
    }

    /// Fetches one file's raw bytes from the contents endpoint.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, size limit, or response decoding errors.
    pub async fn fetch_raw_file(
        &self,
        owner: &str,
        repo: &str,
        path: &str,
        branch: &str,
        max_bytes: usize,
    ) -> Result<Vec<u8>> {
        let url = self.repo_url(
            owner,
            repo,
            &format!(
                "contents/{}?ref={}",
                encode_path(path),
                encode_segment(branch)
            ),
        );
        let response = self
            .send(HttpMethod::Get, &url, None, "application/vnd.github.raw")
            .await?;
        if response.body.len() > max_bytes {
            return Err(Error::provider(
                "GITHUB_FILE_TOO_LARGE",
                format!("GitHub file exceeds {max_bytes} bytes"),
                Some(response.status),
            ));
        }
        Ok(response.body)
    }

    /// Creates blobs, a tree, a commit, and advances the branch ref.
    ///
    /// # Errors
    ///
    /// Returns transport, HTTP status, missing-token, or response decoding errors.
    pub async fn create_commit(
        &self,
        owner: &str,
        repo: &str,
        branch: &str,
        message: &str,
        files: &[GitHubCommitFile],
    ) -> Result<String> {
        if self.token.is_none() {
            return Err(Error::InvalidInput(
                "GitHub access token is required to create a commit".into(),
            ));
        }
        let branch_ref = format!("heads/{branch}");
        let ref_url = self.repo_url(
            owner,
            repo,
            &format!("git/refs/{}", encode_segment(&branch_ref)),
        );
        let ref_payload = self.send_json(HttpMethod::Get, &ref_url, None).await?;
        let parent_commit_sha = ref_payload
            .pointer("/object/sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                Error::InvalidResponse("GitHub ref response is missing object.sha".into())
            })?;
        let commit_url = self.repo_url(
            owner,
            repo,
            &format!("git/commits/{}", encode_segment(&parent_commit_sha)),
        );
        let commit_payload = self.send_json(HttpMethod::Get, &commit_url, None).await?;
        let base_tree_sha = commit_payload
            .pointer("/tree/sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                Error::InvalidResponse("GitHub commit response is missing tree.sha".into())
            })?;
        let blob_url = self.repo_url(owner, repo, "git/blobs");
        let mut tree_entries = Vec::with_capacity(files.len());
        for file in files {
            let blob_body = self
                .send_json(
                    HttpMethod::Post,
                    &blob_url,
                    Some(&json!({ "content": file.content, "encoding": "utf-8" })),
                )
                .await?;
            let blob_sha = blob_body
                .get("sha")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    Error::InvalidResponse("GitHub blob response is missing sha".into())
                })?;
            tree_entries.push(json!({
                "path": file.path,
                "mode": "100644",
                "type": "blob",
                "sha": blob_sha,
            }));
        }
        let tree_url = self.repo_url(owner, repo, "git/trees");
        let tree_body = self
            .send_json(
                HttpMethod::Post,
                &tree_url,
                Some(&json!({ "base_tree": base_tree_sha, "tree": tree_entries })),
            )
            .await?;
        let tree_sha = tree_body
            .get("sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| Error::InvalidResponse("GitHub tree response is missing sha".into()))?;
        let new_commit_url = self.repo_url(owner, repo, "git/commits");
        let new_commit_body = self
            .send_json(
                HttpMethod::Post,
                &new_commit_url,
                Some(&json!({ "message": message, "tree": tree_sha, "parents": [parent_commit_sha] })),
            )
            .await?;
        let commit_sha = new_commit_body
            .get("sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                Error::InvalidResponse("GitHub commit response is missing sha".into())
            })?;
        self.send(
            HttpMethod::Patch,
            &ref_url,
            Some(&json!({ "sha": commit_sha })),
            "application/vnd.github+json",
        )
        .await?;
        Ok(commit_sha)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;

    #[test]
    fn parses_public_https_repository_urls_and_rejects_http() {
        let parsed = parse_repo_url("https://github.com/octocat/Hello-World.git").expect("url");
        assert_eq!(parsed.owner, "octocat");
        assert_eq!(parsed.repo, "Hello-World");
        assert!(parse_repo_url("http://github.com/octocat/Hello-World").is_err());
    }

    #[test]
    fn builds_public_raw_source_url_with_encoded_segments() {
        assert_eq!(
            raw_source_url("octo cat", "repo", "feature/x", "dir/file name.md"),
            "https://raw.githubusercontent.com/octo%20cat/repo/feature%2Fx/dir/file%20name.md"
        );
    }

    #[tokio::test]
    async fn resolves_branch_and_lists_recursive_tree() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"commit": {"sha": "tree-sha"}}))
            .expect("response");
        transport
            .push_json(&json!({"tree": [{"type": "blob", "path": "README.md", "size": 12}, {"type": "tree", "path": "src"}]}))
            .expect("response");
        let client = GitHubImportClient::new(transport.clone(), Some("token"), "test-agent");
        assert_eq!(
            client
                .resolve_branch("octo", "repo", "main")
                .await
                .expect("branch"),
            "tree-sha"
        );
        let entries = client
            .list_tree("octo", "repo", "tree-sha")
            .await
            .expect("tree");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "README.md");
        assert_eq!(entries[0].size, Some(12));
        let requests = transport.requests();
        assert!(requests[0].url.ends_with("/repos/octo/repo/branches/main"));
        assert!(
            requests[1]
                .url
                .ends_with("/repos/octo/repo/git/trees/tree-sha?recursive=1")
        );
        assert!(
            requests[0]
                .headers
                .iter()
                .any(|(name, value)| name == "X-GitHub-Api-Version" && value == API_VERSION)
        );
        assert!(
            requests[0]
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer token")
        );
    }

    #[tokio::test]
    async fn creates_commit_through_blob_tree_commit_and_patch_ref() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"object": {"sha": "parent"}}))
            .expect("ref");
        transport
            .push_json(&json!({"tree": {"sha": "base-tree"}}))
            .expect("commit");
        transport
            .push_json(&json!({"sha": "blob-sha"}))
            .expect("blob");
        transport
            .push_json(&json!({"sha": "new-tree"}))
            .expect("tree");
        transport
            .push_json(&json!({"sha": "new-commit"}))
            .expect("commit");
        transport.push_response(200, b"{}".to_vec(), "application/json");
        let client = GitHubImportClient::new(transport.clone(), Some("token"), "test-agent");
        let files = vec![GitHubCommitFile {
            path: "docs/a.md".into(),
            content: "# A".into(),
        }];
        let sha = client
            .create_commit("octo", "repo", "main", "sync docs", &files)
            .await
            .expect("commit");
        assert_eq!(sha, "new-commit");
        let requests = transport.requests();
        assert_eq!(requests.len(), 6);
        assert_eq!(requests[0].method, HttpMethod::Get);
        assert_eq!(requests[2].method, HttpMethod::Post);
        assert_eq!(requests[5].method, HttpMethod::Patch);
        assert!(
            requests[5]
                .url
                .ends_with("/repos/octo/repo/git/refs/heads%2Fmain")
        );
        let tree_body: Value =
            serde_json::from_slice(&requests[4].body.clone().expect("body")).expect("json");
        assert_eq!(tree_body["parents"][0], "parent");
    }

    #[tokio::test]
    async fn rejects_raw_file_over_limit() {
        let transport = Arc::new(MockTransport::new());
        transport.push_response(200, b"abcdef".to_vec(), "text/plain");
        let client = GitHubImportClient::new(transport, None, "test-agent");
        let error = client
            .fetch_raw_file("o", "r", "a.md", "main", 3)
            .await
            .expect_err("error");
        assert!(matches!(error, Error::Provider { code, .. } if code == "GITHUB_FILE_TOO_LARGE"));
    }
}

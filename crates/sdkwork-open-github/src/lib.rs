//! GitHub OAuth and REST open-platform client.
//!
//! Endpoint metadata, OAuth authorization URL construction, token exchange,
//! REST request construction, pagination, and response mapping live here so
//! SDKWork consumers only keep policy, persistence, and domain mapping.

#![warn(missing_docs)]

mod import;
mod oauth;
mod public_api;
mod rest;
mod types;
mod webhook;

/// GitHub repository import client and helpers.
pub use import::{
    API_VERSION as GITHUB_API_VERSION, GitHubCommitFile, GitHubImportClient, GitHubTreeEntry,
    ParsedGitHubRepo, RAW_SOURCE_BASE, parse_repo_url, raw_source_url,
};
/// GitHub OAuth client and configuration.
pub use oauth::{GitHubOAuthClient, GitHubOAuthConfig, OAuthExchangeResult};
/// GitHub public (unauthenticated) REST client.
pub use public_api::GitHubPublicApiClient;
/// GitHub authenticated REST client.
pub use rest::GitHubRestClient;
/// GitHub provider response models.
pub use types::{
    GitHubApiIssue, GitHubApiOwner, GitHubApiRelease, GitHubApiRepository, GitHubApiUser,
};

/// GitHub webhook verification and push-event parsing.
pub use webhook::{
    GitHubPushEvent, GitHubWebhookError, verify_webhook_signature, webhook_signature_header,
};

/// GitHub API base URL.
pub const API_BASE: &str = "https://api.github.com";
/// GitHub web origin.
pub const WEB_BASE: &str = "https://github.com";
/// GitHub OAuth authorization endpoint.
pub const AUTHORIZE_URL: &str = "https://github.com/login/oauth/authorize";
/// GitHub OAuth token endpoint.
pub const TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
/// GitHub web login page.
pub const LOGIN_URL: &str = "https://github.com/login";
/// GitHub device authorization verification page.
pub const DEVICE_LOGIN_URL: &str = "https://github.com/login/device";
/// Default GitHub OAuth scopes used by SDKWork integrations.
pub const DEFAULT_SCOPES: &str = "read:user,repo";
/// User-Agent sent to GitHub APIs.
pub const USER_AGENT: &str = "sdkwork-open-github/0.4.0";

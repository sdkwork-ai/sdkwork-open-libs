//! GitHub webhook signature verification and push-event payload parsing.

use std::fmt;

use serde_json::Value;

/// Errors from verifying a GitHub webhook or parsing its push payload.
#[derive(Debug)]
pub enum GitHubWebhookError {
    /// The `X-Hub-Signature-256` header did not start with `sha256=`.
    MissingSha256Prefix,
    /// The HMAC signature did not match the payload.
    InvalidSignature,
    /// The payload was not valid JSON.
    InvalidJson(serde_json::Error),
    /// A required push-event field was missing.
    MissingField(&'static str),
    /// `head_commit.id` was not a 7-64 character hexadecimal commit SHA.
    InvalidCommitSha,
}

impl fmt::Display for GitHubWebhookError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSha256Prefix => {
                write!(formatter, "X-Hub-Signature-256 must use sha256=")
            }
            Self::InvalidSignature => write!(formatter, "webhook signature mismatch"),
            Self::InvalidJson(error) => write!(formatter, "invalid webhook payload: {error}"),
            Self::MissingField(field) => write!(formatter, "payload is missing {field}"),
            Self::InvalidCommitSha => {
                write!(formatter, "head_commit.id must be a hex commit SHA")
            }
        }
    }
}

impl std::error::Error for GitHubWebhookError {}

/// A parsed GitHub push event containing the fields build/deploy triggers need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitHubPushEvent {
    /// Git ref, for example `refs/heads/main`.
    pub git_ref: String,
    /// Repository `clone_url`, falling back to `html_url` when absent.
    pub repository_clone_url: String,
    /// Head commit SHA (7-64 hexadecimal characters).
    pub head_commit_id: String,
    /// Head commit message, when present.
    pub head_commit_message: Option<String>,
    /// Pusher name, when present.
    pub pusher_name: Option<String>,
}

impl GitHubPushEvent {
    /// Parses a GitHub push webhook payload.
    ///
    /// # Errors
    ///
    /// Returns [`GitHubWebhookError`] when the payload is not JSON, a required
    /// field is missing, or `head_commit.id` is not a hexadecimal commit SHA.
    pub fn parse(payload: &[u8]) -> Result<Self, GitHubWebhookError> {
        let parsed: Value =
            serde_json::from_slice(payload).map_err(GitHubWebhookError::InvalidJson)?;
        let git_ref = parsed
            .get("ref")
            .and_then(Value::as_str)
            .ok_or(GitHubWebhookError::MissingField("ref"))?
            .to_owned();
        let repository_clone_url = parsed
            .pointer("/repository/clone_url")
            .or_else(|| parsed.pointer("/repository/html_url"))
            .and_then(Value::as_str)
            .ok_or(GitHubWebhookError::MissingField("repository url"))?
            .to_owned();
        let head_commit_id = parsed
            .pointer("/head_commit/id")
            .and_then(Value::as_str)
            .ok_or(GitHubWebhookError::MissingField("head_commit.id"))?
            .to_owned();
        if head_commit_id.len() < 7
            || head_commit_id.len() > 64
            || !head_commit_id.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(GitHubWebhookError::InvalidCommitSha);
        }
        Ok(Self {
            git_ref,
            repository_clone_url,
            head_commit_id,
            head_commit_message: parsed
                .pointer("/head_commit/message")
                .and_then(Value::as_str)
                .map(str::to_owned),
            pusher_name: parsed
                .pointer("/pusher/name")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
    }
}

/// Builds the `X-Hub-Signature-256` header for a GitHub webhook payload.
#[must_use]
pub fn webhook_signature_header(secret: &str, payload: &[u8]) -> String {
    format!(
        "sha256={}",
        sdkwork_open_core::webhook::sign_hmac_sha256_hex(secret, payload)
    )
}

/// Verifies a GitHub `X-Hub-Signature-256` webhook header.
///
/// # Errors
///
/// Returns [`GitHubWebhookError::MissingSha256Prefix`] when the header does not use the
/// `sha256=` format and [`GitHubWebhookError::InvalidSignature`] when the HMAC does not
/// match the payload or the digest is malformed.
pub fn verify_webhook_signature(
    secret: &str,
    payload: &[u8],
    signature_header: &str,
) -> Result<(), GitHubWebhookError> {
    let digest = signature_header
        .trim()
        .strip_prefix("sha256=")
        .ok_or(GitHubWebhookError::MissingSha256Prefix)?;
    sdkwork_open_core::webhook::verify_hmac_sha256_payload(secret, payload, digest)
        .map_err(|_| GitHubWebhookError::InvalidSignature)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAYLOAD: &[u8] = br#"{
        "ref": "refs/heads/main",
        "repository": {"clone_url": "https://github.com/acme/app.git", "html_url": "https://github.com/acme/app"},
        "head_commit": {"id": "0123456789abcdef0123456789abcdef01234567", "message": "feat: ship"},
        "pusher": {"name": "octocat"}
    }"#;

    #[test]
    fn verifies_sha256_signature_header() {
        let header = webhook_signature_header("secret", PAYLOAD);
        assert!(verify_webhook_signature("secret", PAYLOAD, &header).is_ok());
        assert!(matches!(
            verify_webhook_signature("secret", b"tampered", &header),
            Err(GitHubWebhookError::InvalidSignature)
        ));
        assert!(matches!(
            verify_webhook_signature("secret", PAYLOAD, "deadbeef"),
            Err(GitHubWebhookError::MissingSha256Prefix)
        ));
        let wrong = format!("sha256={}", "0".repeat(64));
        assert!(matches!(
            verify_webhook_signature("secret", PAYLOAD, &wrong),
            Err(GitHubWebhookError::InvalidSignature)
        ));
    }

    #[test]
    fn parses_push_event_with_clone_url_fallback() {
        let event = GitHubPushEvent::parse(PAYLOAD);
        assert!(event.is_ok());
        if let Ok(event) = event {
            assert_eq!(event.git_ref, "refs/heads/main");
            assert_eq!(
                event.repository_clone_url,
                "https://github.com/acme/app.git"
            );
            assert_eq!(
                event.head_commit_id,
                "0123456789abcdef0123456789abcdef01234567"
            );
            assert_eq!(event.head_commit_message.as_deref(), Some("feat: ship"));
            assert_eq!(event.pusher_name.as_deref(), Some("octocat"));
        }
        let fallback = br#"{"ref":"refs/heads/dev","repository":{"html_url":"https://github.com/acme/app"},"head_commit":{"id":"abc1234"}}"#;
        let parsed = GitHubPushEvent::parse(fallback);
        assert!(parsed.is_ok());
        if let Ok(parsed) = parsed {
            assert_eq!(parsed.repository_clone_url, "https://github.com/acme/app");
            assert_eq!(parsed.head_commit_message, None);
            assert_eq!(parsed.pusher_name, None);
        }
    }

    #[test]
    fn rejects_malformed_push_events_and_bad_shas() {
        assert!(matches!(
            GitHubPushEvent::parse(b"not-json"),
            Err(GitHubWebhookError::InvalidJson(_))
        ));
        assert!(matches!(
            GitHubPushEvent::parse(br#"{"ref":"refs/heads/main"}"#),
            Err(GitHubWebhookError::MissingField("repository url"))
        ));
        let bad_sha = br#"{"ref":"refs/heads/main","repository":{"clone_url":"u"},"head_commit":{"id":"xyz"}}"#;
        assert!(matches!(
            GitHubPushEvent::parse(bad_sha),
            Err(GitHubWebhookError::InvalidCommitSha)
        ));
    }
}

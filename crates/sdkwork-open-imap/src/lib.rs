//! IMAP mailbox synchronization adapter.

#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;

use async_imap::Client;
use async_imap::Session;
use async_imap::imap_proto::types::Address;
use async_imap::types::Fetch;
use futures_util::{Stream, StreamExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::crypto::aws_lc_rs;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};

const DEFAULT_SYNC_LIMIT: u32 = 50;
const MAX_SYNC_LIMIT: u32 = 200;

/// IMAP failure categories consumed by mail adapters.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImapError {
    /// The IMAP configuration is incomplete or invalid.
    #[error("{0}")]
    Configuration(String),
    /// The IMAP session or response failed.
    #[error("{0}")]
    Sync(String),
}

/// Crate result alias.
pub type ImapResult<T> = Result<T, ImapError>;

/// IMAP connection configuration.
#[derive(Clone, PartialEq, Eq)]
pub struct ImapConfig {
    /// IMAP server host.
    pub host: String,
    /// IMAP server port.
    pub port: u16,
    /// Whether the connection uses implicit TLS.
    pub use_tls: bool,
    /// IMAP username.
    pub username: String,
    /// Optional IMAP password.
    pub password: Option<String>,
    /// Default mailbox name.
    pub mailbox: String,
}

impl fmt::Debug for ImapConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ImapConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("use_tls", &self.use_tls)
            .field("username", &self.username)
            .field("has_password", &self.password.is_some())
            .field("mailbox", &self.mailbox)
            .finish()
    }
}

/// Mailbox probe result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImapMailboxInfo {
    /// Mailbox name.
    pub mailbox: String,
    /// Number of messages reported by SELECT.
    pub exists: u32,
    /// UIDVALIDITY reported by SELECT, when present.
    pub uid_validity: Option<u32>,
    /// UIDNEXT reported by SELECT, when present.
    pub uid_next: Option<u32>,
}

/// One fetched IMAP message envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImapFetchedMessage {
    /// IMAP UID.
    pub uid: u32,
    /// Decoded subject.
    pub subject: String,
    /// Sender display name.
    pub from_name: Option<String>,
    /// Sender email address.
    pub from_email: String,
    /// INTERNALDATE or envelope date.
    pub received_at: Option<String>,
    /// RFC Message-ID header.
    pub message_id_header: Option<String>,
}

/// Mailbox synchronization result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImapMailboxSyncResult {
    /// Mailbox name.
    pub mailbox: String,
    /// UIDVALIDITY reported by SELECT, when present.
    pub uid_validity: Option<u32>,
    /// Number of messages returned.
    pub synced_count: u32,
    /// Highest returned UID.
    pub highest_uid: Option<u32>,
    /// Fetched messages sorted by UID.
    pub fetched: Vec<ImapFetchedMessage>,
}

enum ImapSession {
    Plain(Session<TcpStream>),
    Tls(Box<Session<TlsStream<TcpStream>>>),
}

impl ImapSession {
    async fn select(&mut self, mailbox: &str) -> ImapResult<async_imap::types::Mailbox> {
        match self {
            Self::Plain(session) => session
                .select(mailbox)
                .await
                .map_err(|error| ImapError::Sync(format!("imap select failed: {error}"))),
            Self::Tls(session) => session
                .select(mailbox)
                .await
                .map_err(|error| ImapError::Sync(format!("imap select failed: {error}"))),
        }
    }

    async fn uid_fetch_messages(
        &mut self,
        uid_set: &str,
        since_uid: u32,
        limit: u32,
    ) -> ImapResult<Vec<ImapFetchedMessage>> {
        match self {
            Self::Plain(session) => {
                let stream = session
                    .uid_fetch(uid_set, "UID ENVELOPE INTERNALDATE")
                    .await
                    .map_err(|error| ImapError::Sync(format!("imap uid fetch failed: {error}")))?;
                collect_fetched_messages(stream, since_uid, limit).await
            }
            Self::Tls(session) => {
                let stream = session
                    .uid_fetch(uid_set, "UID ENVELOPE INTERNALDATE")
                    .await
                    .map_err(|error| ImapError::Sync(format!("imap uid fetch failed: {error}")))?;
                collect_fetched_messages(stream, since_uid, limit).await
            }
        }
    }

    async fn logout(self) -> ImapResult<()> {
        match self {
            Self::Plain(mut session) => session
                .logout()
                .await
                .map_err(|error| ImapError::Sync(format!("imap logout failed: {error}"))),
            Self::Tls(mut session) => session
                .logout()
                .await
                .map_err(|error| ImapError::Sync(format!("imap logout failed: {error}"))),
        }
    }
}

/// IMAP client.
#[derive(Clone, Debug)]
pub struct ImapClient {
    config: ImapConfig,
}

impl ImapClient {
    /// Creates an IMAP client.
    #[must_use]
    pub fn new(config: ImapConfig) -> Self {
        Self { config }
    }

    fn validated_credentials(&self) -> ImapResult<(ImapConfig, String)> {
        let config = self.config.clone();
        if config.host.trim().is_empty() {
            return Err(ImapError::Configuration(
                "imap host is not configured".to_owned(),
            ));
        }
        if config.username.trim().is_empty() {
            return Err(ImapError::Configuration(
                "imap username is not configured".to_owned(),
            ));
        }
        let password = config.password.clone().ok_or_else(|| {
            ImapError::Configuration("imap password is not configured".to_owned())
        })?;
        Ok((config, password))
    }

    async fn connect_session(&self) -> ImapResult<(ImapSession, ImapConfig)> {
        let (config, password) = self.validated_credentials()?;
        let address = format!("{}:{}", config.host, config.port);
        let tcp = TcpStream::connect(&address)
            .await
            .map_err(|error| ImapError::Sync(format!("imap tcp connect failed: {error}")))?;

        if config.use_tls {
            let mut root_store = RootCertStore::empty();
            root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
            let tls_config =
                ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
                    .with_safe_default_protocol_versions()
                    .map_err(|error| {
                        ImapError::Sync(format!("imap tls configuration failed: {error}"))
                    })?
                    .with_root_certificates(root_store)
                    .with_no_client_auth();
            let connector = TlsConnector::from(Arc::new(tls_config));
            let host = config.host.clone();
            let server_name: ServerName<'static> = host
                .try_into()
                .map_err(|error| ImapError::Sync(format!("invalid imap host: {error}")))?;
            let tls = connector
                .connect(server_name, tcp)
                .await
                .map_err(|error| ImapError::Sync(format!("imap tls handshake failed: {error}")))?;
            let client = Client::new(tls);
            let session = client
                .login(&config.username, password.as_str())
                .await
                .map_err(|(error, _)| ImapError::Sync(format!("imap login failed: {error}")))?;
            return Ok((ImapSession::Tls(Box::new(session)), config));
        }

        let client = Client::new(tcp);
        let session = client
            .login(&config.username, password.as_str())
            .await
            .map_err(|(error, _)| ImapError::Sync(format!("imap login failed: {error}")))?;
        Ok((ImapSession::Plain(session), config))
    }

    /// Verifies that the IMAP server accepts the configured login.
    ///
    /// # Errors
    ///
    /// Returns configuration or sync errors.
    pub async fn ping(&self) -> ImapResult<()> {
        let (session, _) = self.connect_session().await?;
        session.logout().await
    }

    /// Selects the configured mailbox and returns its SELECT metadata.
    ///
    /// # Errors
    ///
    /// Returns configuration or sync errors.
    pub async fn probe_mailbox(&self) -> ImapResult<ImapMailboxInfo> {
        let (mut session, config) = self.connect_session().await?;
        let mailbox = session.select(&config.mailbox).await?;
        let result = ImapMailboxInfo {
            mailbox: config.mailbox,
            exists: mailbox.exists,
            uid_validity: mailbox.uid_validity,
            uid_next: mailbox.uid_next,
        };
        session.logout().await?;
        Ok(result)
    }

    /// Fetches envelopes newer than `since_uid` from one mailbox.
    ///
    /// `limit == 0` uses the default of 50 and larger values are capped at 200.
    ///
    /// # Errors
    ///
    /// Returns configuration or sync errors.
    pub async fn sync_mailbox(
        &self,
        mailbox: Option<&str>,
        since_uid: u32,
        limit: u32,
    ) -> ImapResult<ImapMailboxSyncResult> {
        let (mut session, config) = self.connect_session().await?;
        let mailbox_name = mailbox
            .map(str::to_owned)
            .unwrap_or_else(|| config.mailbox.clone());
        let mailbox_info = session.select(&mailbox_name).await?;
        let limit = normalize_sync_limit(limit);
        let uid_set = if since_uid == 0 {
            "1:*".to_owned()
        } else {
            format!("{}:*", since_uid.saturating_add(1))
        };
        let fetched = session
            .uid_fetch_messages(&uid_set, since_uid, limit)
            .await?;
        let highest_uid = fetched.last().map(|message| message.uid);
        let synced_count = fetched.len() as u32;
        session.logout().await?;
        Ok(ImapMailboxSyncResult {
            mailbox: mailbox_name,
            uid_validity: mailbox_info.uid_validity,
            synced_count,
            highest_uid,
            fetched,
        })
    }
}

fn normalize_sync_limit(limit: u32) -> u32 {
    if limit == 0 {
        DEFAULT_SYNC_LIMIT
    } else {
        limit.min(MAX_SYNC_LIMIT)
    }
}

async fn collect_fetched_messages<S>(
    mut stream: S,
    since_uid: u32,
    limit: u32,
) -> ImapResult<Vec<ImapFetchedMessage>>
where
    S: Stream<Item = Result<Fetch, async_imap::error::Error>> + Unpin,
{
    let mut fetched = Vec::new();
    while let Some(item) = stream.next().await {
        let fetch = item.map_err(|error| ImapError::Sync(format!("imap fetch failed: {error}")))?;
        let uid = fetch
            .uid
            .ok_or_else(|| ImapError::Sync("imap fetch missing uid".to_owned()))?;
        if uid <= since_uid {
            continue;
        }
        let envelope = fetch
            .envelope()
            .ok_or_else(|| ImapError::Sync(format!("imap fetch missing envelope for uid {uid}")))?;
        let (from_name, from_email) = envelope
            .from
            .as_ref()
            .and_then(|addresses| addresses.first())
            .map(address_to_email)
            .unwrap_or_else(|| (None, "unknown@mailbox".to_owned()));
        let subject = envelope
            .subject
            .as_ref()
            .and_then(|value| std::str::from_utf8(value).ok())
            .unwrap_or_default()
            .to_owned();
        let received_at = fetch
            .internal_date()
            .map(|value| value.to_rfc3339())
            .or_else(|| {
                envelope
                    .date
                    .as_ref()
                    .and_then(|value| std::str::from_utf8(value).ok())
                    .map(str::to_owned)
            });
        let message_id_header = envelope
            .message_id
            .as_ref()
            .and_then(|value| std::str::from_utf8(value).ok())
            .map(str::to_owned);
        fetched.push(ImapFetchedMessage {
            uid,
            subject,
            from_name,
            from_email,
            received_at,
            message_id_header,
        });
        if fetched.len() as u32 >= limit {
            break;
        }
    }
    fetched.sort_by_key(|message| message.uid);
    Ok(fetched)
}

fn address_to_email(address: &Address<'_>) -> (Option<String>, String) {
    let name = address
        .name
        .as_ref()
        .and_then(|value| std::str::from_utf8(value).ok())
        .map(str::to_owned);
    let mailbox_part = address
        .mailbox
        .as_ref()
        .and_then(|value| std::str::from_utf8(value).ok());
    let host_part = address
        .host
        .as_ref()
        .and_then(|value| std::str::from_utf8(value).ok());
    match (mailbox_part, host_part) {
        (Some(local), Some(domain)) if !local.is_empty() && !domain.is_empty() => {
            (name, format!("{local}@{domain}"))
        }
        (_, Some(host)) if host.contains('@') => (name, host.to_owned()),
        (_, Some(host)) => (name, host.to_owned()),
        _ => (name, "unknown@mailbox".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ImapConfig {
        ImapConfig {
            host: "imap.example.com".to_owned(),
            port: 993,
            use_tls: true,
            username: "user@example.com".to_owned(),
            password: Some("secret-password".to_owned()),
            mailbox: "INBOX".to_owned(),
        }
    }

    #[test]
    fn sync_limit_defaults_and_caps() {
        assert_eq!(normalize_sync_limit(0), 50);
        assert_eq!(normalize_sync_limit(10), 10);
        assert_eq!(normalize_sync_limit(999), 200);
    }

    #[test]
    fn configuration_validation_reports_missing_values() {
        let mut missing_host = config();
        missing_host.host.clear();
        assert!(matches!(
            ImapClient::new(missing_host).validated_credentials(),
            Err(ImapError::Configuration(message)) if message == "imap host is not configured"
        ));
        let mut missing_user = config();
        missing_user.username.clear();
        assert!(matches!(
            ImapClient::new(missing_user).validated_credentials(),
            Err(ImapError::Configuration(message)) if message == "imap username is not configured"
        ));
        let mut missing_password = config();
        missing_password.password = None;
        assert!(matches!(
            ImapClient::new(missing_password).validated_credentials(),
            Err(ImapError::Configuration(message)) if message == "imap password is not configured"
        ));
        assert!(ImapClient::new(config()).validated_credentials().is_ok());
    }

    #[test]
    fn debug_output_redacts_password() {
        let rendered = format!("{:?}", config());
        assert!(!rendered.contains("secret-password"));
        assert!(rendered.contains("has_password: true"));
    }
}

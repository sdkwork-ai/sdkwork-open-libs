//! Official account JSSDK ticket and signature helpers.

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::crypto::sha1_hex;
use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const TICKET_PATH: &str = "/cgi-bin/ticket/getticket";

/// JSSDK ticket response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsSdkTicket {
    /// Ticket string.
    #[serde(default)]
    pub ticket: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
}

/// Signed JSSDK configuration for `wx.config`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsSdkConfig {
    /// Official account app id.
    pub app_id: String,
    /// Signature timestamp.
    pub timestamp: String,
    /// Random nonce.
    pub nonce_str: String,
    /// SHA-1 signature.
    pub signature: String,
}

/// Computes a JSSDK signature for a page URL.
///
/// The URL fragment is removed before signing, matching the browser-side JSSDK behavior.
#[must_use]
pub fn sign_js_sdk(
    app_id: &str,
    ticket: &str,
    nonce_str: &str,
    timestamp: &str,
    url: &str,
) -> JsSdkConfig {
    let canonical_url = url.split('#').next().unwrap_or(url);
    let raw = format!(
        "jsapi_ticket={ticket}&noncestr={nonce_str}&timestamp={timestamp}&url={canonical_url}"
    );
    JsSdkConfig {
        app_id: app_id.to_string(),
        timestamp: timestamp.to_string(),
        nonce_str: nonce_str.to_string(),
        signature: sha1_hex(raw.as_bytes()),
    }
}

/// Official account JSSDK API.
#[derive(Clone, Debug)]
pub struct JsSdkApi {
    app: WechatApp,
}

impl JsSdkApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Fetches a JSSDK ticket (`type=jsapi`).
    pub async fn get_ticket(&self) -> Result<JsSdkTicket> {
        self.app
            .api()
            .get(TICKET_PATH, Query::new().push("type", "jsapi"))
            .await
    }

    /// Fetches a ticket and signs one page URL.
    pub async fn config(&self, nonce_str: &str, timestamp: &str, url: &str) -> Result<JsSdkConfig> {
        let ticket = self.get_ticket().await?;
        Ok(sign_js_sdk(
            self.app.app_id(),
            &ticket.ticket,
            nonce_str,
            timestamp,
            url,
        ))
    }
}

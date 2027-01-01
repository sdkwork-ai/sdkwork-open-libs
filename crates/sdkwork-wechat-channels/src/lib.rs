//! WeChat Video Channels (视频号) API client.
//!
//! The crate covers the official 视频号助手 (live records, window products, leads, live
//! dashboard, commerce compass) and 本地生活 (group-buy products, vouchers, orders, funds,
//! after-sale) endpoints. Token acquisition and quota endpoints are provided by
//! `sdkwork-wechat-protocol` and reachable through [`ChannelsClient::api`].
//!
//! # Example
//!
//! ```
//! use sdkwork_wechat_channels::ChannelsClient;
//! use sdkwork_wechat_protocol::{AppCredentials, WechatApp, WechatConfig};
//! # use sdkwork_wechat_protocol::test_support::MockTransport;
//! # use std::sync::Arc;
//! # let transport = Arc::new(MockTransport::new());
//! let app = WechatApp::with_static_token(
//!     AppCredentials::direct("wx_demo", "secret_demo"),
//!     "token_demo",
//!     transport,
//!     WechatConfig::default(),
//! );
//! let client = ChannelsClient::new(app);
//! assert_eq!(client.app().app_id(), "wx_demo");
//! ```

#![warn(missing_docs)]

pub mod compass;
pub mod leads;
pub mod live;
pub mod local_life;
pub mod window;

use sdkwork_wechat_protocol::{WechatApi, WechatApp};

/// Video channel client exposing typed API modules.
#[derive(Clone, Debug)]
pub struct ChannelsClient {
    app: WechatApp,
}

impl ChannelsClient {
    /// Creates a client from a mode-independent application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Returns the shared application handle.
    #[must_use]
    pub fn app(&self) -> &WechatApp {
        &self.app
    }

    /// Returns the shared authenticated API executor.
    #[must_use]
    pub fn api(&self) -> &WechatApi {
        self.app.api()
    }

    /// Returns the video channel live API.
    #[must_use]
    pub fn live(&self) -> live::LiveApi {
        live::LiveApi::new(self.app.clone())
    }

    /// Returns the leads (留资) API.
    #[must_use]
    pub fn leads(&self) -> leads::LeadsApi {
        leads::LeadsApi::new(self.app.clone())
    }

    /// Returns the commerce compass API.
    #[must_use]
    pub fn compass(&self) -> compass::CompassApi {
        compass::CompassApi::new(self.app.clone())
    }

    /// Returns the window (橱窗) API.
    #[must_use]
    pub fn window(&self) -> window::WindowApi {
        window::WindowApi::new(self.app.clone())
    }

    /// Returns the local-life (本地生活) API.
    #[must_use]
    pub fn local_life(&self) -> local_life::LocalLifeApi {
        local_life::LocalLifeApi::new(self.app.clone())
    }
}

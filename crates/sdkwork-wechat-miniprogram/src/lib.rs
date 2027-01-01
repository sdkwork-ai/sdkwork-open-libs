//! WeChat Mini Program server API client.
//!
//! The client is mode-independent: pass a direct-access [`WechatApp`] or a service-provider
//! authorizer app from `sdkwork-wechat-open-platform`. Login and other component-only wire
//! paths are selected automatically from the app credentials.
//!
//! # Example
//!
//! ```
//! use sdkwork_wechat_miniprogram::MiniProgramClient;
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
//! let client = MiniProgramClient::new(app);
//! assert_eq!(client.app().app_id(), "wx_demo");
//! ```

#![warn(missing_docs)]

pub mod analysis;
pub mod auth;
pub mod customer_service;
pub mod live;
pub mod media;
pub mod message;
pub mod operations;
pub mod qrcode;
pub mod security;
pub mod user;

use sdkwork_wechat_protocol::{WechatApi, WechatApp};

/// Mini program client exposing typed API modules over a shared [`WechatApp`].
#[derive(Clone, Debug)]
pub struct MiniProgramClient {
    app: WechatApp,
}

impl MiniProgramClient {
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

    /// Returns the login/session API.
    #[must_use]
    pub fn auth(&self) -> auth::AuthApi {
        auth::AuthApi::new(self.app.clone())
    }

    /// Returns the user API.
    #[must_use]
    pub fn user(&self) -> user::UserApi {
        user::UserApi::new(self.app.clone())
    }

    /// Returns the QR code, scheme, and short-link API.
    #[must_use]
    pub fn qrcode(&self) -> qrcode::QrCodeApi {
        qrcode::QrCodeApi::new(self.app.clone())
    }

    /// Returns the message and subscribe-message API.
    #[must_use]
    pub fn message(&self) -> message::MessageApi {
        message::MessageApi::new(self.app.clone())
    }

    /// Returns the customer-service API.
    #[must_use]
    pub fn customer_service(&self) -> customer_service::CustomerServiceApi {
        customer_service::CustomerServiceApi::new(self.app.clone())
    }

    /// Returns the content-security API.
    #[must_use]
    pub fn security(&self) -> security::SecurityApi {
        security::SecurityApi::new(self.app.clone())
    }

    /// Returns the temporary-media API.
    #[must_use]
    pub fn media(&self) -> media::MediaApi {
        media::MediaApi::new(self.app.clone())
    }

    /// Returns the data-analysis API.
    #[must_use]
    pub fn analysis(&self) -> analysis::AnalysisApi {
        analysis::AnalysisApi::new(self.app.clone())
    }

    /// Returns the code, audit, release, and domain operations API.
    #[must_use]
    pub fn operations(&self) -> operations::OperationsApi {
        operations::OperationsApi::new(self.app.clone())
    }

    /// Returns the mini program live API.
    #[must_use]
    pub fn live(&self) -> live::LiveApi {
        live::LiveApi::new(self.app.clone())
    }
}

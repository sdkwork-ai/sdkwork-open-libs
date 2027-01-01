//! WeChat official account (subscription and service) server API client.
//!
//! The same typed modules serve subscription and service accounts; [`OfficialAccountKind`]
//! records which account type is operated so callers can gate service-only capabilities such
//! as template messages or web OAuth. Service-provider (component) authorization is selected
//! automatically from [`WechatApp`] credentials for login/OAuth paths.
//!
//! # Example
//!
//! ```
//! use sdkwork_wechat_official_account::{OfficialAccountClient, OfficialAccountKind};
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
//! let client = OfficialAccountClient::new(app, OfficialAccountKind::Service);
//! assert!(client.kind().supports_web_oauth());
//! ```

#![warn(missing_docs)]

pub mod analysis;
pub mod article;
pub mod callback;
pub mod comment;
pub mod draft;
pub mod jssdk;
pub mod kf;
pub mod material;
pub mod menu;
pub mod message;
pub mod oauth;
pub mod publish;
pub mod qrcode;
pub mod types;
pub mod user;

use sdkwork_wechat_protocol::{WechatApi, WechatApp};

/// Official account type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfficialAccountKind {
    /// Subscription account (订阅号).
    Subscription,
    /// Service account (服务号).
    Service,
}

impl OfficialAccountKind {
    /// Returns true for service accounts.
    #[must_use]
    pub const fn is_service(self) -> bool {
        matches!(self, Self::Service)
    }

    /// Template messages are a service-account capability.
    #[must_use]
    pub const fn supports_template_messages(self) -> bool {
        matches!(self, Self::Service)
    }

    /// Web OAuth user authorization is documented for service accounts.
    #[must_use]
    pub const fn supports_web_oauth(self) -> bool {
        matches!(self, Self::Service)
    }

    /// One-time subscription notifications are available to official accounts.
    #[must_use]
    pub const fn supports_subscription_notification(self) -> bool {
        true
    }
}

/// Official account client exposing typed API modules.
#[derive(Clone, Debug)]
pub struct OfficialAccountClient {
    app: WechatApp,
    kind: OfficialAccountKind,
}

impl OfficialAccountClient {
    /// Creates a client for the given account type.
    #[must_use]
    pub fn new(app: WechatApp, kind: OfficialAccountKind) -> Self {
        Self { app, kind }
    }

    /// Returns the operated account type.
    #[must_use]
    pub fn kind(&self) -> OfficialAccountKind {
        self.kind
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

    /// Returns the custom-menu API.
    #[must_use]
    pub fn menu(&self) -> menu::MenuApi {
        menu::MenuApi::new(self.app.clone(), self.kind)
    }

    /// Returns the message API (customer service, template, subscription, mass).
    #[must_use]
    pub fn message(&self) -> message::MessageApi {
        message::MessageApi::new(self.app.clone(), self.kind)
    }

    /// Returns the material API.
    #[must_use]
    pub fn material(&self) -> material::MaterialApi {
        material::MaterialApi::new(self.app.clone())
    }

    /// Returns the draft API.
    #[must_use]
    pub fn draft(&self) -> draft::DraftApi {
        draft::DraftApi::new(self.app.clone())
    }

    /// Returns the publication API.
    #[must_use]
    pub fn publish(&self) -> publish::PublishApi {
        publish::PublishApi::new(self.app.clone())
    }

    /// Returns the comment/leave-message API.
    #[must_use]
    pub fn comment(&self) -> comment::CommentApi {
        comment::CommentApi::new(self.app.clone())
    }

    /// Returns the user/tag API.
    #[must_use]
    pub fn user(&self) -> user::UserApi {
        user::UserApi::new(self.app.clone())
    }

    /// Returns the QR code and short-link API.
    #[must_use]
    pub fn qrcode(&self) -> qrcode::QrCodeApi {
        qrcode::QrCodeApi::new(self.app.clone())
    }

    /// Returns the data-analysis API.
    #[must_use]
    pub fn analysis(&self) -> analysis::AnalysisApi {
        analysis::AnalysisApi::new(self.app.clone())
    }

    /// Returns the web OAuth API.
    #[must_use]
    pub fn oauth(&self) -> oauth::OAuthApi {
        oauth::OAuthApi::new(self.app.clone())
    }

    /// Returns the JSSDK API.
    #[must_use]
    pub fn jssdk(&self) -> jssdk::JsSdkApi {
        jssdk::JsSdkApi::new(self.app.clone())
    }

    /// Returns the customer-service account/session API.
    #[must_use]
    pub fn kf(&self) -> kf::KfApi {
        kf::KfApi::new(self.app.clone())
    }
}

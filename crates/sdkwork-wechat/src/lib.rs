//! SDKWork WeChat Open API facade.
//!
//! Re-exports the protocol primitives and every domain client: mini program, official account,
//! payment, video channels, and the Open Platform service-provider layer.
//!
//! # Example
//!
//! ```
//! use sdkwork_wechat::{AppCredentials, WechatApp, WechatConfig};
//! # use sdkwork_wechat::protocol::test_support::MockTransport;
//! # use std::sync::Arc;
//! # let transport = Arc::new(MockTransport::new());
//! let app = WechatApp::with_static_token(
//!     AppCredentials::direct("wx_demo", "secret_demo"),
//!     "token_demo",
//!     transport,
//!     WechatConfig::default(),
//! );
//! assert_eq!(app.app_id(), "wx_demo");
//! ```

#![warn(missing_docs)]

/// Video channel client.
pub use sdkwork_wechat_channels as channels;
/// Mini program client.
pub use sdkwork_wechat_miniprogram as miniprogram;
/// Official account client.
pub use sdkwork_wechat_official_account as official_account;
/// Open Platform third-party (service-provider) client.
pub use sdkwork_wechat_open_platform as open_platform;
/// WeChat Pay client.
pub use sdkwork_wechat_payment as payment;
/// Shared protocol primitives.
pub use sdkwork_wechat_protocol as protocol;

pub use sdkwork_wechat_channels::ChannelsClient;
pub use sdkwork_wechat_miniprogram::MiniProgramClient;
pub use sdkwork_wechat_official_account::{OfficialAccountClient, OfficialAccountKind};
pub use sdkwork_wechat_open_platform::OpenPlatformClient;
pub use sdkwork_wechat_payment::{PartnerPaymentClient, PaymentClient, PaymentCredentials};
pub use sdkwork_wechat_protocol::{
    AccessToken, AccessTokenProvider, AppCredentials, Error, HttpMethod, Query, Result,
    StaticTokenProvider, TokenConfig, TokenMode, WechatApi, WechatApp, WechatConfig,
    WechatTransport,
};

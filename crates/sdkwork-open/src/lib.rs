//! SDKWork open-platform umbrella facade.
//!
//! Re-exports the shared core and every platform client: WeChat (mini program, official account,
//! payment, video channels, Open Platform), Alipay, Weibo, X, Meta, Google, and Apple.
//!
//! # Example
//!
//! ```
//! use sdkwork_open::core::Query;
//! assert!(Query::new().is_empty());
//! ```

#![warn(missing_docs)]

/// Alipay open-platform client.
pub use sdkwork_open_alipay as alipay;
/// Apple open-platform client.
pub use sdkwork_open_apple as apple;
/// Shared transport, error, token, and OAuth primitives.
pub use sdkwork_open_core as core;
/// Unified provider registry and OAuth/OIDC integration client.
pub mod oauth;
/// Google open-platform client.
pub use sdkwork_open_google as google;
/// Meta Graph API client.
pub use sdkwork_open_meta as meta;
/// Common payment models and provider abstraction.
pub use sdkwork_open_payment as payment;
/// Weibo open-platform client.
pub use sdkwork_open_weibo as weibo;
/// X (Twitter) API v2 client.
pub use sdkwork_open_x as x;
/// WeChat open-platform clients.
pub use sdkwork_wechat as wechat;

/// Agora RTC token adapter.
pub use sdkwork_open_agora as agora;
/// Alibaba Cloud RPC, OSS, ECS, SMS, and DirectMail client.
pub use sdkwork_open_aliyun as aliyun;
/// AWS SigV4, S3, SES, and EC2 client.
pub use sdkwork_open_aws as aws;
/// Microsoft Azure Entra ID, Blob, Graph mail, and ARM client.
pub use sdkwork_open_azure as azure;
/// Cloud compute capability contracts.
pub use sdkwork_open_cloud as cloud;
pub use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpResponse, HttpTransport, Result};
/// GitHub OAuth and REST client.
pub use sdkwork_open_github as github;
/// Honor Push Kit server client.
pub use sdkwork_open_honor as honor;
/// Huawei Cloud AppStage knowledge protocol helpers.
pub use sdkwork_open_huawei as huawei;
/// LiveKit RTC token adapter.
pub use sdkwork_open_livekit as livekit;
/// Mailgun email adapter.
pub use sdkwork_open_mailgun as mailgun;
/// Meizu Flyme Push server client.
pub use sdkwork_open_meizu as meizu;
/// Email/SMS messaging capability contracts.
pub use sdkwork_open_messaging as messaging;
/// Model-provider gateway endpoint metadata.
pub use sdkwork_open_model as model;
/// OPPO Push server client.
pub use sdkwork_open_oppo as oppo;
/// PayPal Orders client.
pub use sdkwork_open_paypal as paypal;
/// Postmark email adapter.
pub use sdkwork_open_postmark as postmark;
/// Provider-neutral cloud push contracts and registry.
pub use sdkwork_open_push as push;
/// Resend email adapter.
pub use sdkwork_open_resend as resend;
/// Real-time audio/video capability contracts.
pub use sdkwork_open_rtc as rtc;
/// SendGrid email adapter.
pub use sdkwork_open_sendgrid as sendgrid;
/// SMTP email transport adapter.
pub use sdkwork_open_smtp as smtp;
/// Object storage capability contracts.
pub use sdkwork_open_storage as storage;
/// Stripe payment client.
pub use sdkwork_open_stripe as stripe;
/// Tencent Cloud TC3, COS, CVM, SMS, and SES client.
pub use sdkwork_open_tencentcloud as tencentcloud;
/// vivo Push server client.
pub use sdkwork_open_vivo as vivo;
/// Volcengine RTC token adapter.
pub use sdkwork_open_volcengine as volcengine;
/// Standards-based Web Push client (VAPID + aes128gcm).
pub use sdkwork_open_webpush as webpush;
/// Windows Push Notification Services client.
pub use sdkwork_open_wns as wns;
/// Xiaomi MiPush server client.
pub use sdkwork_open_xiaomi as xiaomi;

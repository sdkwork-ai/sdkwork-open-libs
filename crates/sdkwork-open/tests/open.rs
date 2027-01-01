//! Umbrella facade tests.

use std::sync::Arc;

use sdkwork_open::core::test_support::MockTransport;
use sdkwork_open::{alipay, apple, google, meta, weibo, x};

#[test]
fn facade_exposes_all_open_platform_clients() {
    let transport = Arc::new(MockTransport::new());
    let _ = alipay::AlipayCredentials::new("app", "key");
    let _ = weibo::WeiboCredentials::new("app", "secret");
    let _ = meta::MetaCredentials::new("app", "secret");
    let _ = apple::AppleKey::new("team", "kid", "pem");
    let _ = google::GoogleOAuthClient::new("id", "secret", transport.clone());
    let _ = x::XClient::app_only("bearer", transport);
    let config = sdkwork_open::wechat::WechatConfig::default();
    assert_eq!(config.base_url, "https://api.weixin.qq.com");
}

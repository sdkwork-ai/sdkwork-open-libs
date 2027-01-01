//! Integration tests for this crate.

use sdkwork_wechat::protocol::test_support::MockTransport;
use sdkwork_wechat::{
    AppCredentials, ChannelsClient, MiniProgramClient, OfficialAccountClient, OfficialAccountKind,
    OpenPlatformClient, PartnerPaymentClient, PaymentClient, PaymentCredentials, WechatApp,
    WechatConfig,
};
use std::sync::Arc;

#[test]
fn facade_reexports_all_domains() {
    let transport = Arc::new(MockTransport::new());
    let app = WechatApp::with_static_token(
        AppCredentials::direct("wx_demo", "secret_demo"),
        "token_demo",
        transport.clone(),
        WechatConfig::default(),
    );
    let mini = MiniProgramClient::new(app.clone());
    assert_eq!(mini.app().app_id(), "wx_demo");
    let official = OfficialAccountClient::new(app.clone(), OfficialAccountKind::Service);
    assert!(official.kind().is_service());
    let channels = ChannelsClient::new(app.clone());
    assert_eq!(channels.app().app_id(), "wx_demo");
    let _ = OpenPlatformClient::new(
        "wx_component",
        "secret_demo",
        Arc::new(sdkwork_wechat::open_platform::MemoryVerifyTicketProvider::new("ticket")),
        transport.clone(),
        WechatConfig::default(),
    );
    let credentials = PaymentCredentials::new(
        "1900000109",
        "SERIAL",
        "not-a-real-key",
        "0123456789abcdef0123456789abcdef",
    );
    assert!(PaymentClient::new(&credentials, "wx_demo", transport.clone()).is_err());
    assert!(PartnerPaymentClient::new(&credentials, "wx_demo", transport).is_err());
}

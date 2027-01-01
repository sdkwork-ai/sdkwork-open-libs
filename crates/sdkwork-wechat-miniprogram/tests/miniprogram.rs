//! Integration tests for this crate.

use std::sync::Arc;

use sdkwork_wechat_miniprogram::MiniProgramClient;
use sdkwork_wechat_miniprogram::message::SubscribeMessageRequest;
use sdkwork_wechat_miniprogram::qrcode::WxaCodeRequest;
use sdkwork_wechat_protocol::test_support::MockTransport;
use sdkwork_wechat_protocol::{
    AppCredentials, Query, Result, StaticTokenProvider, WechatApp, WechatConfig,
};
use serde_json::Value;

fn direct_app(transport: Arc<MockTransport>) -> WechatApp {
    WechatApp::with_static_token(
        AppCredentials::direct("wx_mini", "secret_demo"),
        "app_token_demo",
        transport,
        WechatConfig::default(),
    )
}

#[tokio::test]
async fn code2session_direct_uses_app_secret() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"openid":"o1","session_key":"sk","unionid":"u1"}))?;
    let client = MiniProgramClient::new(direct_app(transport.clone()));
    let session = client.auth().code2_session("js_code_demo").await?;
    assert_eq!(session.openid, "o1");
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(request.url.contains("/sns/jscode2session?"));
    assert!(request.url.contains("appid=wx_mini"));
    assert!(request.url.contains("secret=secret_demo"));
    assert!(request.url.contains("js_code=js_code_demo"));
    assert!(!request.url.contains("access_token"));
    Ok(())
}

#[tokio::test]
async fn code2session_component_uses_component_endpoint() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"openid":"o2","session_key":"sk2"}))?;
    let app = WechatApp::component(
        "wx_mini",
        "wx_component",
        Arc::new(StaticTokenProvider::new("app_token_demo")),
        Arc::new(StaticTokenProvider::new("component_token_demo")),
        transport.clone(),
        WechatConfig::default(),
    );
    let client = MiniProgramClient::new(app);
    let session = client.auth().code2_session("js_code_demo").await?;
    assert_eq!(session.openid, "o2");
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(request.url.contains("/sns/component/jscode2session?"));
    assert!(request.url.contains("component_appid=wx_component"));
    assert!(
        request
            .url
            .contains("component_access_token=component_token_demo")
    );
    assert!(!request.url.contains("secret="));
    Ok(())
}

#[tokio::test]
async fn wxa_code_returns_binary_image() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_response(200, vec![137, 80, 78, 71], "image/png");
    let client = MiniProgramClient::new(direct_app(transport.clone()));
    let bytes = client
        .qrcode()
        .get_wxa_code(&WxaCodeRequest {
            path: "pages/index/index".to_string(),
            width: Some(430),
            ..WxaCodeRequest::default()
        })
        .await?;
    assert_eq!(bytes, vec![137, 80, 78, 71]);
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(
        request
            .url
            .ends_with("/wxa/getwxacode?access_token=app_token_demo")
    );
    let body: Value = serde_json::from_slice(&request.body.unwrap_or_default())?;
    assert_eq!(body["path"], "pages/index/index");
    assert_eq!(body["width"], 430);
    Ok(())
}

#[tokio::test]
async fn subscribe_message_posts_expected_body() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    let client = MiniProgramClient::new(direct_app(transport.clone()));
    let request = SubscribeMessageRequest {
        touser: "o1".to_string(),
        template_id: "tmpl_1".to_string(),
        page: None,
        miniprogram_state: None,
        lang: None,
        data: serde_json::json!({"thing1":{"value":"demo"}}),
    };
    client.message().send_subscribe_message(&request).await?;
    let sent = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(
        sent.url
            .ends_with("/cgi-bin/message/subscribe/send?access_token=app_token_demo")
    );
    let body: Value = serde_json::from_slice(&sent.body.unwrap_or_default())?;
    assert_eq!(body["touser"], "o1");
    assert_eq!(body["data"]["thing1"]["value"], "demo");
    Ok(())
}

#[tokio::test]
async fn phone_number_returns_typed_info() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","phone_info":{"phoneNumber":"+8613800000000","purePhoneNumber":"13800000000","countryCode":"86","watermark":{"timestamp":1,"appid":"wx_mini"}}}))?;
    let client = MiniProgramClient::new(direct_app(transport.clone()));
    let phone = client.user().get_phone_number("code_demo", None).await?;
    assert_eq!(phone.pure_phone_number, "13800000000");
    assert_eq!(phone.country_code, "86");
    Ok(())
}

#[tokio::test]
async fn generic_api_executor_reaches_catalog_endpoint() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errcode_desc":"ok"}))?;
    let client = MiniProgramClient::new(direct_app(transport.clone()));
    let _: Value = client
        .api()
        .request_json(
            sdkwork_wechat_protocol::HttpMethod::Post,
            "/wxa/getwxadevinfo",
            Query::new(),
            Some(&serde_json::json!({})),
        )
        .await?;
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(request.url.contains("/wxa/getwxadevinfo"));
    Ok(())
}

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

#[tokio::test]
async fn release_sends_explicit_empty_object_and_raw_operations_preserve_payloads() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    transport.push_json(&serde_json::json!({"auditid":"audit-1"}))?;
    transport.push_json(&serde_json::json!({"status":2}))?;
    let client = MiniProgramClient::new(direct_app(transport.clone()));
    client.operations().release_code().await?;
    client
        .operations()
        .commit_code_raw(&serde_json::json!({
            "template_id": "tpl-1",
            "ext_json": "{}",
            "user_version": "1.0.0",
            "user_desc": "build"
        }))
        .await?;
    let audit = client
        .operations()
        .submit_audit_raw(&serde_json::json!({
            "item_list": [{"address":"pages/index"}],
            "feedback_info": "first release"
        }))
        .await?;
    assert_eq!(audit["auditid"], "audit-1");
    let status = client.operations().get_audit_status_raw("audit-1").await?;
    assert_eq!(status["status"], 2);
    let requests = transport.requests();
    assert!(requests[0].url.contains("/wxa/release"));
    let release_body: Value =
        serde_json::from_slice(&requests[0].body.clone().unwrap_or_default())?;
    assert_eq!(release_body, serde_json::json!({}));
    assert!(requests[1].url.contains("/wxa/commit"));
    assert!(requests[2].url.contains("/wxa/submit_audit"));
    assert!(requests[3].url.contains("/wxa/get_auditstatus"));
    Ok(())
}

#[tokio::test]
async fn rollback_scopes_domain_and_privacy_operations_post_expected_bodies() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"version_list":[]}))?;
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    let client = MiniProgramClient::new(direct_app(transport.clone()));
    client
        .operations()
        .revert_code_release_to(Some("v1"))
        .await?;
    client
        .operations()
        .modify_request_domains("add", &["https://api.example.com".to_string()])
        .await?;
    client
        .operations()
        .set_privacy_setting(&serde_json::json!({"privacy_ver":1}))
        .await?;
    let requests = transport.requests();
    assert!(
        requests[0]
            .url
            .contains("/wxa/revertcoderelease?app_version=v1")
    );
    assert!(requests[1].url.contains("/wxa/modify_domain"));
    let domain_body: Value = serde_json::from_slice(&requests[1].body.clone().unwrap_or_default())?;
    assert_eq!(domain_body["action"], "add");
    assert_eq!(domain_body["requestdomain"][0], "https://api.example.com");
    assert!(
        requests[2]
            .url
            .contains("/cgi-bin/component/setprivacysetting")
    );
    let privacy_body: Value =
        serde_json::from_slice(&requests[2].body.clone().unwrap_or_default())?;
    assert_eq!(privacy_body["privacy_ver"], 1);
    Ok(())
}

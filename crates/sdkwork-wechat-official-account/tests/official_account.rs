//! Integration tests for this crate.

use std::sync::Arc;

use sdkwork_wechat_official_account::article::Article;
use sdkwork_wechat_official_account::callback::OfficialAccountCallback;
use sdkwork_wechat_official_account::jssdk::sign_js_sdk;
use sdkwork_wechat_official_account::menu::{Menu, MenuButton};
use sdkwork_wechat_official_account::qrcode::show_qrcode_image_url;
use sdkwork_wechat_official_account::{OfficialAccountClient, OfficialAccountKind};
use sdkwork_wechat_protocol::test_support::MockTransport;
use sdkwork_wechat_protocol::{
    AppCredentials, Query, Result, StaticTokenProvider, WechatApp, WechatConfig,
};
use serde_json::Value;

const ENCODING_AES_KEY: &str = "AwoRGB8mLTQ7QklQV15lbHN6gYiPlp2kq7K5wMfO1dw";

fn direct_app(transport: Arc<MockTransport>) -> WechatApp {
    WechatApp::with_static_token(
        AppCredentials::direct("gh_demo", "secret_demo"),
        "app_token_demo",
        transport,
        WechatConfig::default(),
    )
}

#[tokio::test]
async fn menu_create_posts_button_tree() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    let client = OfficialAccountClient::new(
        direct_app(transport.clone()),
        OfficialAccountKind::Subscription,
    );
    let menu = Menu {
        button: vec![MenuButton {
            button_type: Some("click".to_string()),
            name: "今日".to_string(),
            key: Some("V100".to_string()),
            ..MenuButton::default()
        }],
    };
    client.menu().create(&menu).await?;
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(
        request
            .url
            .ends_with("/cgi-bin/menu/create?access_token=app_token_demo")
    );
    let body: Value = serde_json::from_slice(&request.body.unwrap_or_default())?;
    assert_eq!(body["button"][0]["type"], "click");
    assert_eq!(body["button"][0]["key"], "V100");
    Ok(())
}

#[tokio::test]
async fn menu_create_raw_preserves_provider_action_fields() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    let client =
        OfficialAccountClient::new(direct_app(transport.clone()), OfficialAccountKind::Service);
    let body = serde_json::json!({
        "button": [{
            "name": "图文",
            "type": "media_id",
            "media_id": "MEDIA_123"
        }]
    });
    client.menu().create_raw(&body).await?;
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(
        request
            .url
            .ends_with("/cgi-bin/menu/create?access_token=app_token_demo")
    );
    let sent: Value = serde_json::from_slice(&request.body.unwrap_or_default())?;
    assert_eq!(sent["button"][0]["type"], "media_id");
    assert_eq!(sent["button"][0]["media_id"], "MEDIA_123");
    Ok(())
}

#[test]
fn qr_show_image_url_encodes_the_ticket() {
    assert_eq!(
        show_qrcode_image_url("ticket+/="),
        "https://mp.weixin.qq.com/cgi-bin/showqrcode?ticket=ticket%2B%2F%3D"
    );
}

#[tokio::test]
async fn custom_message_and_draft_use_expected_paths() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    transport.push_json(&serde_json::json!({"media_id":"draft_media_1"}))?;
    let client =
        OfficialAccountClient::new(direct_app(transport.clone()), OfficialAccountKind::Service);
    client
        .message()
        .send_custom_text("openid_demo", "hello")
        .await?;
    let article = Article {
        title: "标题".to_string(),
        content: "<p>正文</p>".to_string(),
        thumb_media_id: Some("thumb_1".to_string()),
        ..Article::default()
    };
    let added = client.draft().add(&[article]).await?;
    assert_eq!(added.media_id, "draft_media_1");
    let requests = transport.requests();
    assert!(requests[0].url.contains("/cgi-bin/message/custom/send"));
    assert!(requests[1].url.contains("/cgi-bin/draft/add"));
    let body: Value = serde_json::from_slice(&requests[1].body.clone().unwrap_or_default())?;
    assert_eq!(body["articles"][0]["title"], "标题");
    Ok(())
}

#[tokio::test]
async fn web_oauth_component_path_uses_component_token() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"access_token":"oauth_tok","expires_in":7200,"refresh_token":"oauth_refresh","openid":"o1","scope":"snsapi_base"}))?;
    let app = WechatApp::component(
        "gh_authorizer",
        "wx_component",
        Arc::new(StaticTokenProvider::new("authorizer_token_demo")),
        Arc::new(StaticTokenProvider::new("component_token_demo")),
        transport.clone(),
        WechatConfig::default(),
    );
    let client = OfficialAccountClient::new(app, OfficialAccountKind::Service);
    let url =
        client
            .oauth()
            .authorize_url("https://example.com/cb", "snsapi_userinfo", "state_1")?;
    assert!(url.contains("appid=gh_authorizer"));
    assert!(url.contains("component_appid=wx_component"));
    assert!(url.contains("#wechat_redirect"));
    let token = client.oauth().exchange_code("code_demo").await?;
    assert_eq!(token.openid, "o1");
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(request.url.contains("/sns/oauth2/component/access_token?"));
    assert!(
        request
            .url
            .contains("component_access_token=component_token_demo")
    );
    assert!(!request.url.contains("secret="));
    Ok(())
}

#[tokio::test]
async fn template_message_renders_template_payload() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","msgid":12345}))?;
    let client =
        OfficialAccountClient::new(direct_app(transport.clone()), OfficialAccountKind::Service);
    let response = client
        .message()
        .send_template(
            &sdkwork_wechat_official_account::message::TemplateMessageRequest {
                touser: "o1".to_string(),
                template_id: "tmpl".to_string(),
                url: None,
                miniprogram: None,
                data: serde_json::json!({"first":{"value":"hi"}}),
                client_msg_id: None,
            },
        )
        .await?;
    assert_eq!(response.msgid, 12345);
    Ok(())
}

#[tokio::test]
async fn generic_api_executor_reaches_catalog_endpoint() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    let client =
        OfficialAccountClient::new(direct_app(transport.clone()), OfficialAccountKind::Service);
    let _: Value = client
        .api()
        .request_json(
            sdkwork_wechat_protocol::HttpMethod::Get,
            "/cgi-bin/getcallbackip",
            Query::new(),
            None,
        )
        .await?;
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(request.url.contains("/cgi-bin/getcallbackip"));
    Ok(())
}

#[test]
fn jssdk_signature_matches_documented_algorithm() {
    let config = sign_js_sdk(
        "wx_demo",
        "ticket",
        "nonce",
        "1700000000",
        "https://example.com/path#fragment",
    );
    assert_eq!(config.signature, "673c0d9b9c52f1bca4926c166dbfe53ce6f34c75");
}

#[test]
fn callback_decrypts_and_parses_text_message() -> Result<()> {
    let callback = OfficialAccountCallback::new("token_demo", ENCODING_AES_KEY, "gh_demo")?;
    let xml = "<xml><ToUserName><![CDATA[gh_demo]]></ToUserName><FromUserName><![CDATA[openid_1]]></FromUserName><CreateTime>1700000000</CreateTime><MsgType><![CDATA[text]]></MsgType><Content><![CDATA[hello]]></Content><MsgId>123</MsgId></xml>";
    let encrypt = callback.encrypt_reply(xml)?;
    let timestamp = "1700000000";
    let nonce = "nonce_demo";
    let msg_signature = callback.message_signature(timestamp, nonce, &encrypt);
    let message = callback.parse_encrypted(&msg_signature, timestamp, nonce, &encrypt)?;
    assert!(message.is_text());
    assert_eq!(message.content.as_deref(), Some("hello"));
    assert_eq!(message.from_user_name, "openid_1");
    Ok(())
}

#[test]
fn callback_rejects_wrong_signature() -> Result<()> {
    let callback = OfficialAccountCallback::new("token_demo", ENCODING_AES_KEY, "gh_demo")?;
    assert!(!callback.verify_signature("bad", "1700000000", "nonce"));
    Ok(())
}

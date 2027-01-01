//! Integration tests for this crate.

use std::sync::Arc;

use sdkwork_wechat_open_platform::{
    ComponentCallbackCrypto, MemoryVerifyTicketProvider, OpenPlatformClient,
};
use sdkwork_wechat_protocol::test_support::MockTransport;
use sdkwork_wechat_protocol::token::AccessTokenProvider;
use sdkwork_wechat_protocol::{Query, Result, WechatConfig};
use serde_json::Value;

const ENCODING_AES_KEY: &str = "AwoRGB8mLTQ7QklQV15lbHN6gYiPlp2kq7K5wMfO1dw";

fn client(transport: Arc<MockTransport>) -> OpenPlatformClient {
    OpenPlatformClient::new(
        "wx_component",
        "component_secret_demo",
        Arc::new(MemoryVerifyTicketProvider::new("ticket_demo")),
        transport,
        WechatConfig::default(),
    )
}

#[tokio::test]
async fn component_token_uses_verify_ticket() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport
        .push_json(&serde_json::json!({"component_access_token":"comp_tok","expires_in":7200}))?;
    let client = client(transport.clone());
    let token = client.component_access_token().await?;
    assert_eq!(token.value, "comp_tok");
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(
        request
            .url
            .contains("/cgi-bin/component/api_component_token")
    );
    let body: Value = serde_json::from_slice(&request.body.unwrap_or_default())?;
    assert_eq!(body["component_appid"], "wx_component");
    assert_eq!(body["component_verify_ticket"], "ticket_demo");
    Ok(())
}

#[tokio::test]
async fn pre_auth_and_query_auth_use_component_token() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport
        .push_json(&serde_json::json!({"component_access_token":"comp_tok","expires_in":7200}))?;
    transport.push_json(&serde_json::json!({"pre_auth_code":"pre_1","expires_in":600}))?;
    transport.push_json(&serde_json::json!({"authorization_info":{"authorizer_appid":"wx_authorizer","authorizer_access_token":"auth_tok","expires_in":7200,"authorizer_refresh_token":"refresh_1","func_info":[{"funcscope_category":{"id":18}}]}}))?;
    let client = client(transport.clone());
    let pre_auth = client.create_pre_auth_code().await?;
    assert_eq!(pre_auth.pre_auth_code, "pre_1");
    let auth = client
        .query_auth("auth_code_demo")
        .await?
        .authorization_info;
    assert_eq!(auth.authorizer_appid, "wx_authorizer");
    assert_eq!(auth.func_info[0].funcscope_category.id, 18);
    let requests = transport.requests();
    assert!(requests[1].url.contains("access_token=comp_tok"));
    assert!(
        requests[2]
            .url
            .contains("/cgi-bin/component/api_query_auth")
    );
    Ok(())
}

#[tokio::test]
async fn authorizer_token_provider_refreshes_and_rotates_refresh_token() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport
        .push_json(&serde_json::json!({"component_access_token":"comp_tok","expires_in":7200}))?;
    transport.push_json(&serde_json::json!({"authorizer_access_token":"auth_new","expires_in":7200,"authorizer_refresh_token":"refresh_new"}))?;
    let client = client(transport.clone());
    let provider = client.authorizer_token_provider("wx_authorizer", "refresh_initial", None);
    let token = provider.force_refresh().await?;
    assert_eq!(token.value, "auth_new");
    assert_eq!(provider.refresh_token().await, "refresh_new");
    let requests = transport.requests();
    assert!(
        requests[1]
            .url
            .contains("/cgi-bin/component/api_authorizer_token")
    );
    assert!(requests[1].url.contains("access_token=comp_tok"));
    Ok(())
}

#[tokio::test]
async fn authorizer_app_uses_authorizer_token_for_business_calls() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","key":"value"}))?;
    let client = client(transport.clone());
    let (app, _provider) = client.authorizer_app(
        "wx_authorizer",
        "refresh_initial",
        Some(sdkwork_wechat_protocol::AccessToken::new("auth_seed", 7200)),
    );
    assert!(app.is_component());
    let _: Value = app.api().get("/cgi-bin/demo", Query::new()).await?;
    let requests = transport.requests();
    assert!(requests[0].url.contains("access_token=auth_seed"));
    Ok(())
}

#[tokio::test]
async fn callback_parses_encrypted_verify_ticket() -> Result<()> {
    let callback = ComponentCallbackCrypto::new("token_demo", ENCODING_AES_KEY, "wx_component")?;
    let xml = "<xml><AppId><![CDATA[wx_component]]></AppId><CreateTime>1700000000</CreateTime><InfoType><![CDATA[component_verify_ticket]]></InfoType><ComponentVerifyTicket><![CDATA[ticket_new]]></ComponentVerifyTicket></xml>";
    let encrypt = callback.encrypt(xml)?;
    let timestamp = "1700000000";
    let nonce = "nonce_demo";
    let msg_signature = callback.message_signature(timestamp, nonce, &encrypt);
    let message = callback.parse_verify_ticket(&msg_signature, timestamp, nonce, &encrypt)?;
    assert!(message.is_verify_ticket());
    assert_eq!(message.component_verify_ticket, "ticket_new");
    assert_eq!(message.app_id, "wx_component");
    Ok(())
}

#[test]
fn authorization_url_contains_pre_auth_code() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    let client = client(transport);
    let url =
        client.mobile_authorization_url("pre_auth", "https://example.com/callback", Some("2"))?;
    assert!(url.contains("pre_auth_code=pre_auth"));
    assert!(url.contains("redirect_uri=https%3A%2F%2Fexample.com%2Fcallback"));
    Ok(())
}

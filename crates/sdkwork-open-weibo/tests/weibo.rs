//! Integration tests for the Weibo client.

use std::sync::Arc;

use sdkwork_open_core::test_support::MockTransport;
use sdkwork_open_core::{Error, Result};
use sdkwork_open_weibo::{WeiboClient, WeiboCredentials};

#[tokio::test]
async fn verify_credentials_uses_access_token_query() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({
        "id": 1001,
        "idstr": "1001",
        "screen_name": "demo_user"
    }))?;
    let client = WeiboClient::with_static_token(
        WeiboCredentials::new("app_key", "app_secret"),
        "token_1",
        transport.clone(),
    );
    let user = client.verify_credentials().await?;
    assert_eq!(user.screen_name, "demo_user");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(request.url.contains("/2/account/verify_credentials.json"));
    assert!(request.url.contains("access_token=token_1"));
    Ok(())
}

#[tokio::test]
async fn update_status_posts_form_body() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"id": 2, "idstr": "2", "text": "hello"}))?;
    let client = WeiboClient::with_static_token(
        WeiboCredentials::new("app_key", "app_secret"),
        "token_1",
        transport.clone(),
    );
    let status = client.update_status("hello").await?;
    assert_eq!(status.text, "hello");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(request.url.contains("/2/statuses/update.json"));
    let body = String::from_utf8_lossy(&request.body.clone().unwrap_or_default()).into_owned();
    assert!(body.contains("status=hello"));
    Ok(())
}

#[tokio::test]
async fn oauth_code_exchange_uses_form_and_client_credentials() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({
        "access_token": "oauth_token",
        "expires_in": 3600,
        "uid": "1001"
    }))?;
    let client = WeiboClient::new(
        WeiboCredentials::new("app_key", "app_secret"),
        transport.clone(),
    );
    let token = client
        .exchange_code("code_1", "https://example.com/cb")
        .await?;
    assert_eq!(token.access_token, "oauth_token");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(request.url.ends_with("/oauth2/access_token"));
    let body = String::from_utf8_lossy(&request.body.clone().unwrap_or_default()).into_owned();
    assert!(body.contains("grant_type=authorization_code"));
    assert!(body.contains("code=code_1"));
    assert!(body.contains("client_id=app_key"));
    Ok(())
}

#[tokio::test]
async fn api_error_envelope_maps_to_provider_error() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"error_code": 21327, "error": "expired_token"}))?;
    let client = WeiboClient::with_static_token(
        WeiboCredentials::new("app_key", "app_secret"),
        "expired",
        transport,
    );
    let error = client.verify_credentials().await.err();
    assert!(matches!(error, Some(Error::Provider { ref code, .. }) if code == "21327"));
    Ok(())
}

#[tokio::test]
async fn comments_and_follow_endpoints_are_typed() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"comments":[{"id":1,"idstr":"1","text":"hi","user":{"id":2,"screen_name":"u"}}],"total_number":1}))?;
    transport.push_json(&serde_json::json!({"id":2,"screen_name":"u"}))?;
    let client = WeiboClient::with_static_token(
        WeiboCredentials::new("app_key", "app_secret"),
        "token_1",
        transport.clone(),
    );
    let comments = client.comments_for_status("100", Some(10), None).await?;
    assert_eq!(comments.total_number, Some(1));
    assert_eq!(comments.comments[0].text, "hi");
    let followed = client.follow("2").await?;
    assert_eq!(followed.screen_name, "u");
    let requests = transport.requests();
    assert!(requests[0].url.contains("/2/comments/show.json"));
    assert!(requests[1].url.contains("/2/friendships/create.json"));
    let body = String::from_utf8_lossy(&requests[1].body.clone().unwrap_or_default()).into_owned();
    assert!(body.contains("uid=2"));
    Ok(())
}

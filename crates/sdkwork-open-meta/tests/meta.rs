//! Integration tests for the Meta client.

use std::sync::Arc;

use hmac::{Hmac, Mac as _};
use sdkwork_open_core::test_support::MockTransport;
use sdkwork_open_core::{Error, Result};
use sdkwork_open_meta::webhook::{verify_webhook_challenge, verify_webhook_signature};
use sdkwork_open_meta::{MetaClient, MetaCredentials};
use sha2::Sha256;

#[tokio::test]
async fn graph_me_adds_access_token_and_appsecret_proof() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"id": "u1", "name": "Demo"}))?;
    let client = MetaClient::with_static_token(
        MetaCredentials::new("app_id", "app_secret"),
        "user_token",
        transport.clone(),
    );
    let me = client.me(Some("id,name")).await?;
    assert_eq!(me["id"], "u1");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(request.url.contains("https://graph.facebook.com/v23.0/me"));
    assert!(request.url.contains("access_token=user_token"));
    assert!(request.url.contains("appsecret_proof="));
    assert!(request.url.contains("fields=id%2Cname"));
    Ok(())
}

#[tokio::test]
async fn page_post_posts_json_body() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"id": "post_1"}))?;
    let client = MetaClient::with_static_token(
        MetaCredentials::new("app_id", "app_secret"),
        "page_token",
        transport.clone(),
    );
    let value = client
        .publish_page_post("123", "hello", Some("https://example.com"))
        .await?;
    assert_eq!(value["id"], "post_1");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(request.url.contains("/v23.0/123/feed"));
    let body: serde_json::Value = serde_json::from_slice(&request.body.unwrap_or_default())?;
    assert_eq!(body["message"], "hello");
    assert_eq!(body["link"], "https://example.com");
    Ok(())
}

#[tokio::test]
async fn graph_error_maps_to_provider_error() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_response(
        400,
        serde_json::to_vec(&serde_json::json!({"error": {"message": "Invalid OAuth access token.", "type": "OAuthException", "code": 190}}))?,
        "application/json",
    );
    let client = MetaClient::with_static_token(
        MetaCredentials::new("app_id", "app_secret"),
        "bad_token",
        transport,
    );
    let error = client.me(None).await.err();
    assert!(matches!(error, Some(Error::Provider { ref code, .. }) if code == "190"));
    Ok(())
}

#[test]
fn webhook_signature_is_verified() {
    let body = b"{\"object\":\"page\"}";
    let mut mac = match Hmac::<Sha256>::new_from_slice(b"app_secret") {
        Ok(mac) => mac,
        Err(_) => return,
    };
    mac.update(body);
    let signature = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    assert!(verify_webhook_signature("app_secret", body, &signature));
    assert!(!verify_webhook_signature("wrong", body, &signature));
    assert!(verify_webhook_challenge("subscribe", "verify_me", "challenge_1", "verify_me").is_ok());
    assert!(verify_webhook_challenge("subscribe", "bad", "challenge_1", "verify_me").is_err());
}

#[test]
fn webhook_body_is_verified_and_parsed() -> Result<()> {
    use sdkwork_open_meta::parse_verified_webhook;
    let body = "{\"object\":\"page\",\"entry\":[{\"id\":\"page_1\",\"time\":1700000000,\"changes\":[{\"field\":\"feed\",\"value\":{\"item\":\"post\"}}]}]}";
    let mut mac = Hmac::<Sha256>::new_from_slice(b"app_secret")
        .map_err(|_| Error::Crypto("hmac".to_string()))?;
    mac.update(body.as_bytes());
    let signature = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    let webhook = parse_verified_webhook("app_secret", body, &signature)?;
    assert_eq!(webhook.object, "page");
    assert_eq!(webhook.entry[0].id, "page_1");
    assert!(
        webhook.entry[0]
            .changes
            .as_ref()
            .is_some_and(|changes| !changes.is_empty())
    );
    assert!(parse_verified_webhook("app_secret", body, "sha256=bad").is_err());
    Ok(())
}

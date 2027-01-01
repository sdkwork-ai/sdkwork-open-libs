//! Integration tests for the X client.

use std::sync::Arc;

use sdkwork_open_core::test_support::MockTransport;
use sdkwork_open_core::{Error, Result, generate_pkce};
use sdkwork_open_x::oauth::XOAuth2Client;
use sdkwork_open_x::{CreateTweetRequest, XClient};

#[tokio::test]
async fn create_tweet_uses_bearer_and_posts_body() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"data": {"id": "1", "text": "hello"}}))?;
    let client = XClient::app_only("bearer_demo", transport.clone());
    let response = client
        .create_tweet(&CreateTweetRequest {
            text: "hello".to_string(),
            ..CreateTweetRequest::default()
        })
        .await?;
    assert_eq!(
        response
            .data
            .as_ref()
            .and_then(|data| data.get("id"))
            .and_then(|id| id.as_str()),
        Some("1")
    );
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(request.url.ends_with("/2/tweets"));
    assert!(
        request
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value == "Bearer bearer_demo")
    );
    let body: serde_json::Value = serde_json::from_slice(&request.body.unwrap_or_default())?;
    assert_eq!(body["text"], "hello");
    Ok(())
}

#[tokio::test]
async fn oauth_pkce_url_and_code_exchange_use_confidential_client() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"access_token": "user_token", "token_type": "bearer", "expires_in": 7200, "refresh_token": "refresh_1"}))?;
    let pkce = generate_pkce();
    let oauth = XOAuth2Client::new("client_id", Some("client_secret"), transport.clone());
    let url = oauth.authorization_url(
        "https://example.com/cb",
        "state_1",
        &["tweet.read", "tweet.write"],
        &pkce,
    )?;
    assert!(url.starts_with("https://x.com/i/oauth2/authorize?"));
    assert!(url.contains("code_challenge_method=S256"));
    assert!(url.contains(&pkce.challenge));
    let token = oauth
        .exchange_code("code_1", &pkce.verifier, "https://example.com/cb")
        .await?;
    assert_eq!(token.access_token, "user_token");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(request.url.ends_with("/2/oauth2/token"));
    assert!(
        request
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value.starts_with("Basic "))
    );
    let body = String::from_utf8_lossy(&request.body.unwrap_or_default()).into_owned();
    assert!(body.contains("grant_type=authorization_code"));
    assert!(body.contains("code_verifier="));
    Ok(())
}

#[tokio::test]
async fn api_error_maps_to_provider_error() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_response(
        403,
        serde_json::to_vec(&serde_json::json!({"title": "Forbidden", "detail": "missing scope", "type": "about:blank", "status": 403}))?,
        "application/json",
    );
    let client = XClient::user("token", transport);
    let error = client.get_tweet("1", None).await.err();
    assert!(matches!(
        error,
        Some(Error::Provider {
            status: Some(403),
            ..
        })
    ));
    Ok(())
}

#[tokio::test]
async fn likes_and_bookmarks_use_expected_paths() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"data": {"liked": true}}))?;
    transport.push_json(&serde_json::json!({"data": {"bookmarked": true}}))?;
    let client = XClient::user("user_token", transport.clone());
    client.like_tweet("u1", "t1").await?;
    client.bookmark_tweet("u1", "t1").await?;
    let requests = transport.requests();
    assert!(requests[0].url.ends_with("/users/u1/likes"));
    assert!(requests[1].url.ends_with("/users/u1/bookmarks"));
    let body: serde_json::Value =
        serde_json::from_slice(&requests[0].body.clone().unwrap_or_default())?;
    assert_eq!(body["tweet_id"], "t1");
    Ok(())
}

#[test]
fn oauth1_signature_matches_rfc_style_vector() -> Result<()> {
    use sdkwork_open_x::XOAuth1Credentials;
    let credentials = XOAuth1Credentials::new(
        "xvz1evFS4wEEPTGEFPHBog",
        "kAcSOqF21Fu85e7zjz7ZN2U4ZRhfV3WpwPAoE3Z7kBw",
        "370773112-GmHxMAgYyLbNEtIKZeRNFsMKPR9EyMZeS9weJAEb",
        "LswwdoUaIvS8ltyTt5jkRh4J50vUPVVHtR6bQHxNmAg",
    );
    let header = credentials.authorization_header(
        "POST",
        "https://api.twitter.com/1.1/statuses/update.json",
        &[(
            "status".to_string(),
            "Hello Ladies + Gentlemen, a signed OAuth request!".to_string(),
        )],
        Some(1_318_622_958),
        Some("kYjzVBB8Y0ZFabxSWbWovY3uYSQ2pTgmZeNu2VS4cg"),
    )?;
    assert!(header.starts_with("OAuth "));
    assert!(
        header.contains("oauth_signature=\"2cTL4PiU78RaF1RztlnSKgfjfMQ%3D\""),
        "header={header}"
    );
    Ok(())
}

#[tokio::test]
async fn oauth1_media_upload_uses_multipart_and_oauth_header() -> Result<()> {
    use sdkwork_open_x::{XOAuth1Client, XOAuth1Credentials};
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"media_id": 123, "media_id_string": "123"}))?;
    let client = XOAuth1Client::new(
        XOAuth1Credentials::new("ck", "cs", "at", "ats"),
        transport.clone(),
    );
    let value = client
        .upload_media(
            "demo.png",
            "image/png",
            vec![1u8, 2, 3],
            Some("tweet_image"),
        )
        .await?;
    assert_eq!(value["media_id_string"], "123");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(
        request
            .url
            .contains("upload.twitter.com/1.1/media/upload.json")
    );
    assert!(
        request
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value.starts_with("OAuth "))
    );
    let body = request.body.unwrap_or_default();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("name=\"media\""));
    assert!(text.contains("tweet_image"));
    Ok(())
}

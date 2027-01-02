//! Integration tests for the Alipay client.

use std::collections::BTreeMap;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use rsa::RsaPrivateKey;
use rsa::pkcs1v15::{Signature as RsaSignature, VerifyingKey};
use rsa::pkcs8::{
    DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding,
};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use sdkwork_open_alipay::client::{sign_request_content, verify_notify_content};
use sdkwork_open_alipay::{
    AlipayClient, AlipayCredentials, AlipayTradePrecreateRequest, sign_content, verify_signature,
};
use sdkwork_open_core::test_support::MockTransport;
use sdkwork_open_core::{Error, Result};
use sha2::Sha256;
use url::form_urlencoded;

fn test_keys() -> Result<(String, String)> {
    let mut rng = rand::thread_rng();
    let key =
        RsaPrivateKey::new(&mut rng, 2048).map_err(|error| Error::Crypto(error.to_string()))?;
    let private = key
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    let public = key
        .to_public_key()
        .to_public_key_pem(LineEnding::LF)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    Ok((private.to_string(), public))
}

#[tokio::test]
async fn trade_precreate_signs_and_parses_gateway_response() -> Result<()> {
    let (private, public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({
        "alipay_trade_precreate_response": {
            "code": "10000",
            "msg": "Success",
            "out_trade_no": "order_1",
            "qr_code": "https://qr.alipay.com/abc"
        }
    }))?;
    let credentials = AlipayCredentials::new("2021000000000000", &private);
    let client = AlipayClient::new(credentials, transport.clone())?;
    let response = client
        .trade_precreate(&AlipayTradePrecreateRequest {
            out_trade_no: "order_1".to_string(),
            total_amount: "0.01".to_string(),
            subject: "demo".to_string(),
            ..AlipayTradePrecreateRequest::default()
        })
        .await?;
    assert_eq!(response.qr_code, "https://qr.alipay.com/abc");
    let request = transport.last_request().ok_or(Error::Signature)?;
    let body = String::from_utf8_lossy(&request.body.clone().unwrap_or_default()).into_owned();
    let mut params: BTreeMap<String, String> = form_urlencoded::parse(body.as_bytes())
        .into_owned()
        .collect();
    assert_eq!(
        params.get("method").map(String::as_str),
        Some("alipay.trade.precreate")
    );
    assert_eq!(
        params.get("app_id").map(String::as_str),
        Some("2021000000000000")
    );
    assert!(
        params
            .get("biz_content")
            .is_some_and(|value| value.contains("order_1"))
    );
    let signature = params.remove("sign").ok_or(Error::Signature)?;
    let content = sign_request_content(&params);
    let key = rsa::RsaPublicKey::from_public_key_pem(&public)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    let signature_bytes = STANDARD.decode(signature)?;
    let signature =
        RsaSignature::try_from(signature_bytes.as_slice()).map_err(|_| Error::Signature)?;
    VerifyingKey::<Sha256>::new(key)
        .verify(content.as_bytes(), &signature)
        .map_err(|_| Error::Signature)?;
    Ok(())
}

#[test]
fn notify_verification_accepts_valid_and_rejects_tampered() -> Result<()> {
    let (private, public) = test_keys()?;
    let credentials =
        AlipayCredentials::new("2021000000000000", &private).with_alipay_public_key(public);
    let transport = Arc::new(MockTransport::new());
    let client = AlipayClient::new(credentials, transport)?;
    let mut params = BTreeMap::new();
    params.insert("app_id".to_string(), "2021000000000000".to_string());
    params.insert("out_trade_no".to_string(), "order_1".to_string());
    params.insert(
        "trade_no".to_string(),
        "2027010122000000000000000001".to_string(),
    );
    params.insert("trade_status".to_string(), "TRADE_SUCCESS".to_string());
    params.insert("total_amount".to_string(), "0.01".to_string());
    params.insert("sign_type".to_string(), "RSA2".to_string());
    let content = verify_notify_content(&params);
    let key = RsaPrivateKey::from_pkcs8_pem(&private)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    let signing_key = rsa::pkcs1v15::SigningKey::<Sha256>::new(key);
    let signature = signing_key.sign(content.as_bytes());
    params.insert("sign".to_string(), STANDARD.encode(signature.to_bytes()));
    let notify = client.parse_notify(&params)?;
    assert_eq!(notify.trade_status.as_deref(), Some("TRADE_SUCCESS"));
    assert_eq!(notify.out_trade_no.as_deref(), Some("order_1"));
    let mut tampered = params.clone();
    tampered.insert("total_amount".to_string(), "9.99".to_string());
    assert!(matches!(
        client.parse_notify(&tampered),
        Err(Error::Signature)
    ));
    Ok(())
}

#[tokio::test]
async fn oauth_token_and_app_auth_requests_include_expected_fields() -> Result<()> {
    let (private, _public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({
        "alipay_system_oauth_token_response": {
            "access_token": "oauth_tok",
            "user_id": "2088000000000000",
            "expires_in": 7200,
            "refresh_token": "oauth_refresh",
            "re_expires_in": 7200
        }
    }))?;
    transport.push_json(&serde_json::json!({
        "alipay_open_auth_token_app_response": {
            "code": "10000",
            "msg": "Success",
            "app_auth_token": "app_auth_1",
            "app_refresh_token": "app_refresh_1",
            "auth_app_id": "2088000000000001",
            "expires_in": 31536000,
            "re_expires_in": 31536000,
            "user_id": "2088000000000000"
        }
    }))?;
    let credentials = AlipayCredentials::new("2021000000000000", &private)
        .with_app_auth_token("app_auth_existing");
    let client = AlipayClient::new(credentials, transport.clone())?;
    let token = client.exchange_oauth_code("auth_code_1").await?;
    assert_eq!(token.access_token, "oauth_tok");
    let app_auth = client.exchange_app_auth_code("app_auth_code").await?;
    assert_eq!(app_auth.app_auth_token, "app_auth_1");
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    let first = String::from_utf8_lossy(&requests[0].body.clone().unwrap_or_default()).into_owned();
    assert!(first.contains("method=alipay.system.oauth.token"));
    assert!(first.contains("grant_type=authorization_code"));
    assert!(first.contains("app_auth_token=app_auth_existing"));
    let second =
        String::from_utf8_lossy(&requests[1].body.clone().unwrap_or_default()).into_owned();
    assert!(second.contains("method=alipay.open.auth.token.app"));
    Ok(())
}
#[tokio::test]
async fn common_payment_adapter_maps_qr_scene() -> Result<()> {
    use sdkwork_open_payment::{
        Currency, Money, PaymentProvider, PaymentRequest, PaymentScene, PaymentStatus,
    };
    let (private, _public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({
        "alipay_trade_precreate_response": {
            "code": "10000",
            "msg": "Success",
            "out_trade_no": "order_adapter",
            "qr_code": "https://qr.alipay.com/adapter"
        }
    }))?;
    let client = AlipayClient::new(
        AlipayCredentials::new("2021000000000000", &private),
        transport,
    )?;
    let provider: &dyn PaymentProvider = &client;
    let intent = provider
        .create_payment(&PaymentRequest {
            out_trade_no: "order_adapter".to_string(),
            amount: Money::from_minor(1, Currency::Cny),
            description: "demo".to_string(),
            notify_url: "https://example.com/notify".to_string(),
            return_url: None,
            payer_reference: None,
            client_ip: None,
            scene: PaymentScene::QrCode,
            metadata: None,
        })
        .await
        .map_err(|error| Error::Provider {
            code: "PAYMENT_ADAPTER".to_string(),
            message: error.to_string(),
            status: None,
        })?;
    assert_eq!(intent.status, PaymentStatus::RequiresAction);
    assert_eq!(
        intent.qr_code.as_deref(),
        Some("https://qr.alipay.com/adapter")
    );
    Ok(())
}
#[tokio::test]
async fn mini_program_scene_uses_trade_create_and_returns_trade_no() -> Result<()> {
    use sdkwork_open_payment::{
        Currency, Money, PaymentProvider, PaymentRequest, PaymentScene, PaymentStatus,
    };
    let (private, _public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({
        "alipay_trade_create_response": {
            "code": "10000",
            "msg": "Success",
            "trade_no": "2027010122000000000000000002",
            "out_trade_no": "order_mini"
        }
    }))?;
    let client = AlipayClient::new(
        AlipayCredentials::new("2021000000000000", &private),
        transport.clone(),
    )?;
    let provider: &dyn PaymentProvider = &client;
    let intent = provider
        .create_payment(&PaymentRequest {
            out_trade_no: "order_mini".to_string(),
            amount: Money::from_minor(1, Currency::Cny),
            description: "mini".to_string(),
            notify_url: "https://example.com/notify".to_string(),
            return_url: None,
            payer_reference: Some("2088000000000000".to_string()),
            client_ip: None,
            scene: PaymentScene::MiniProgram,
            metadata: None,
        })
        .await
        .map_err(|error| Error::Provider {
            code: "PAYMENT_ADAPTER".to_string(),
            message: error.to_string(),
            status: None,
        })?;
    assert_eq!(intent.status, PaymentStatus::RequiresAction);
    assert_eq!(
        intent.raw.as_ref().and_then(|raw| raw["trade_no"].as_str()),
        Some("2027010122000000000000000002")
    );
    let request = transport.last_request().ok_or(Error::Signature)?;
    let body = String::from_utf8_lossy(&request.body.unwrap_or_default()).into_owned();
    assert!(body.contains("alipay.trade.create"));
    assert!(body.contains("buyer_id"));
    Ok(())
}

#[test]
fn rsa2_content_signature_round_trips_and_rejects_tampering() -> Result<()> {
    let (private, public) = test_keys()?;
    let content = "app_id=2021000000000000&total_amount=12.34";
    let signature = sign_content(&private, content)?;
    assert!(verify_signature(&public, content, &signature)?);
    assert!(!verify_signature(
        &public,
        "app_id=2021000000000000&total_amount=99.99",
        &signature
    )?);
    assert!(verify_signature(&public, content, "not-base64!").is_err());
    Ok(())
}

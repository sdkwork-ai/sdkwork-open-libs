//! Integration tests for this crate.

use std::sync::Arc;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use md5::{Digest as _, Md5};
use rsa::RsaPrivateKey;
use rsa::pkcs8::{EncodePrivateKey, EncodePublicKey, LineEnding};

use sdkwork_wechat_payment::Error;
use sdkwork_wechat_payment::config::PaymentCredentials;
use sdkwork_wechat_payment::direct::PaymentClient;
use sdkwork_wechat_payment::models::{
    JsapiRequest, OrderAmount, PartnerJsapiRequest, Payer, TransactionResponse,
};
use sdkwork_wechat_payment::notify::{NotificationHeaders, verify_and_decrypt_notification};
use sdkwork_wechat_payment::partner::PartnerPaymentClient;
use sdkwork_wechat_payment::sign::{MerchantSigner, PlatformVerifier};
use sdkwork_wechat_payment::v2::{V2Credentials, V2OrderQuery, V2PaymentClient};
use sdkwork_wechat_protocol::test_support::MockTransport;

const API_V3_KEY: &str = "0123456789abcdef0123456789abcdef";

fn test_keys() -> sdkwork_wechat_payment::Result<(String, String)> {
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

fn header_signature(header: &str) -> Option<&str> {
    let start = header.find("signature=\"")? + "signature=\"".len();
    let end = header[start..].find('"')? + start;
    Some(&header[start..end])
}

#[test]
fn authorization_header_is_verifiable() -> sdkwork_wechat_payment::Result<()> {
    let (private, public) = test_keys()?;
    let signer = MerchantSigner::new("1900000109", "SERIAL_DEMO", &private)?;
    let header = signer.authorization_header(
        "POST",
        "/v3/pay/transactions/jsapi",
        "{\"a\":1}",
        1_700_000_000,
        "nonce_1",
    )?;
    assert!(header.starts_with("WECHATPAY2-SHA256-RSA2048 mchid=\"1900000109\""));
    let signature = header_signature(&header).ok_or(Error::Signature)?;
    let verifier = PlatformVerifier::new(&public)?;
    verifier.verify(
        "POST\n/v3/pay/transactions/jsapi\n1700000000\nnonce_1\n{\"a\":1}\n",
        signature,
    )?;
    Ok(())
}

#[test]
fn jsapi_pay_params_are_verifiable() -> sdkwork_wechat_payment::Result<()> {
    let (private, public) = test_keys()?;
    let signer = MerchantSigner::new("1900000109", "SERIAL_DEMO", &private)?;
    let params = signer.jsapi_pay_params("wx_app", "wx_prepay", 1_700_000_000, "nonce_2")?;
    assert_eq!(params.package, "prepay_id=wx_prepay");
    assert_eq!(params.sign_type, "RSA");
    let verifier = PlatformVerifier::new(&public)?;
    verifier.verify(
        "wx_app\n1700000000\nnonce_2\nprepay_id=wx_prepay\n",
        &params.pay_sign,
    )?;
    Ok(())
}

#[tokio::test]
async fn direct_jsapi_transaction_posts_signed_body() -> sdkwork_wechat_payment::Result<()> {
    let (private, _public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport
        .push_json(&serde_json::json!({"prepay_id":"wx_prepay"}))
        .map_err(Error::Protocol)?;
    let credentials = PaymentCredentials::new("1900000109", "SERIAL_DEMO", &private, API_V3_KEY);
    let client = PaymentClient::new(&credentials, "wx_app", transport.clone())?;
    let request = JsapiRequest {
        description: "demo".to_string(),
        out_trade_no: "order_1".to_string(),
        notify_url: "https://example.com/notify".to_string(),
        amount: OrderAmount {
            total: 1,
            currency: Some("CNY".to_string()),
        },
        payer: Payer::openid("openid_1"),
        ..JsapiRequest::default()
    };
    let response = client.jsapi_transaction(&request).await?;
    assert_eq!(response.prepay_id, "wx_prepay");
    let sent = transport.last_request().ok_or(Error::Signature)?;
    assert!(sent.url.ends_with("/v3/pay/transactions/jsapi"));
    assert!(
        sent.headers
            .iter()
            .any(|(name, value)| name == "Authorization"
                && value.starts_with("WECHATPAY2-SHA256-RSA2048"))
    );
    let body: serde_json::Value = serde_json::from_slice(&sent.body.unwrap_or_default())?;
    assert_eq!(body["appid"], "wx_app");
    assert_eq!(body["mchid"], "1900000109");
    assert_eq!(body["payer"]["openid"], "openid_1");
    Ok(())
}

#[tokio::test]
async fn partner_jsapi_transaction_injects_service_provider_fields()
-> sdkwork_wechat_payment::Result<()> {
    let (private, _public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport
        .push_json(&serde_json::json!({"prepay_id":"wx_prepay_partner"}))
        .map_err(Error::Protocol)?;
    let credentials = PaymentCredentials::new("1900000109", "SERIAL_DEMO", &private, API_V3_KEY);
    let client = PartnerPaymentClient::new(&credentials, "wx_sp_app", transport.clone())?;
    let request = PartnerJsapiRequest {
        sub_mchid: "1900000200".to_string(),
        sub_appid: Some("wx_sub_app".to_string()),
        description: "demo".to_string(),
        out_trade_no: "order_2".to_string(),
        notify_url: "https://example.com/notify".to_string(),
        amount: OrderAmount {
            total: 2,
            currency: None,
        },
        payer: Payer {
            openid: None,
            sp_openid: None,
            sub_openid: Some("sub_openid_1".to_string()),
        },
        ..PartnerJsapiRequest::default()
    };
    let response = client.jsapi_transaction(&request).await?;
    assert_eq!(response.prepay_id, "wx_prepay_partner");
    let sent = transport.last_request().ok_or(Error::Signature)?;
    assert!(sent.url.ends_with("/v3/pay/partner/transactions/jsapi"));
    let body: serde_json::Value = serde_json::from_slice(&sent.body.unwrap_or_default())?;
    assert_eq!(body["sp_mchid"], "1900000109");
    assert_eq!(body["sp_appid"], "wx_sp_app");
    assert_eq!(body["sub_mchid"], "1900000200");
    assert_eq!(body["sub_appid"], "wx_sub_app");
    Ok(())
}

#[test]
fn notification_is_verified_and_decrypted() -> sdkwork_wechat_payment::Result<()> {
    let (private, public) = test_keys()?;
    let cipher = Aes256Gcm::new_from_slice(API_V3_KEY.as_bytes())
        .map_err(|_| Error::Config("invalid key".to_string()))?;
    let nonce = b"123456789012";
    let associated_data = b"transaction";
    let plaintext = serde_json::to_vec(
        &serde_json::json!({"out_trade_no":"order_1","transaction_id":"tx_1","trade_state":"SUCCESS"}),
    )?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: &plaintext,
                aad: associated_data,
            },
        )
        .map_err(|_| Error::Crypto("encryption failed".to_string()))?;
    let envelope = serde_json::json!({
        "id": "notify_1",
        "create_time": "2027-01-01T00:00:00+08:00",
        "event_type": "TRANSACTION.SUCCESS",
        "resource_type": "encrypt-resource",
        "resource": {
            "algorithm": "AEAD_AES_256_GCM",
            "ciphertext": STANDARD.encode(ciphertext),
            "associated_data": "transaction",
            "nonce": "123456789012",
            "original_type": "transaction",
        },
        "summary": "paid",
    });
    let body = serde_json::to_string(&envelope)?;
    let signer = MerchantSigner::new("platform", "SERIAL_DEMO", &private)?;
    let message = format!("1700000000\nnonce_3\n{body}\n");
    let signature = signer.sign_message(&message)?;
    let headers = NotificationHeaders {
        timestamp: "1700000000".to_string(),
        nonce: "nonce_3".to_string(),
        signature,
        serial: "SERIAL_DEMO".to_string(),
    };
    let verifier = PlatformVerifier::new(&public)?;
    let (envelope, resource) = verify_and_decrypt_notification::<TransactionResponse>(
        &verifier, API_V3_KEY, &headers, &body,
    )?;
    assert_eq!(envelope.event_type, "TRANSACTION.SUCCESS");
    assert_eq!(resource.data.out_trade_no, "order_1");
    assert_eq!(resource.data.transaction_id.as_deref(), Some("tx_1"));
    Ok(())
}

#[tokio::test]
async fn v2_order_query_verifies_response_signature() -> sdkwork_wechat_payment::Result<()> {
    let transport = Arc::new(MockTransport::new());
    let fields = [
        ("out_trade_no", "order_1"),
        ("result_code", "SUCCESS"),
        ("return_code", "SUCCESS"),
        ("total_fee", "100"),
        ("trade_state", "SUCCESS"),
        ("transaction_id", "tx_1"),
    ];
    let mut pairs: Vec<String> = fields
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    pairs.sort();
    let signing = format!("{}&key=key_demo", pairs.join("&"));
    let sign = hex::encode_upper(Md5::digest(signing.as_bytes()));
    let xml = format!(
        "<xml><return_code><![CDATA[SUCCESS]]></return_code><result_code><![CDATA[SUCCESS]]></result_code><out_trade_no><![CDATA[order_1]]></out_trade_no><trade_state><![CDATA[SUCCESS]]></trade_state><transaction_id><![CDATA[tx_1]]></transaction_id><total_fee>100</total_fee><sign><![CDATA[{sign}]]></sign></xml>"
    );
    transport.push_response(200, xml.into_bytes(), "text/xml");
    let client = V2PaymentClient::new(
        V2Credentials::new("wx_app", "1900000109", "key_demo"),
        transport,
    );
    let response = client
        .order_query(&V2OrderQuery {
            out_trade_no: Some("order_1".to_string()),
            transaction_id: None,
        })
        .await?;
    assert_eq!(response.trade_state, "SUCCESS");
    assert_eq!(response.transaction_id, "tx_1");
    Ok(())
}
#[tokio::test]
async fn common_payment_adapter_maps_native_qr_scene() -> sdkwork_wechat_payment::Result<()> {
    use sdkwork_open_payment::{
        Currency, Money, PaymentProvider, PaymentRequest, PaymentScene, PaymentStatus,
    };
    let (private, _public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport
        .push_json(&serde_json::json!({"code_url": "weixin://pay/native"}))
        .map_err(Error::Protocol)?;
    let credentials = PaymentCredentials::new("1900000109", "SERIAL_DEMO", &private, API_V3_KEY);
    let client = PaymentClient::new(&credentials, "wx_app", transport)?;
    let provider: &dyn PaymentProvider = &client;
    let intent = provider
        .create_payment(&PaymentRequest {
            out_trade_no: "order_native".to_string(),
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
        .map_err(|error| Error::Config(error.to_string()))?;
    assert_eq!(intent.status, PaymentStatus::RequiresAction);
    assert_eq!(intent.qr_code.as_deref(), Some("weixin://pay/native"));
    Ok(())
}

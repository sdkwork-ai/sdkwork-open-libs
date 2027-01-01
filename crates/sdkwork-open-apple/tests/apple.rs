//! Integration tests for the Apple client.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use p256::SecretKey;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::{EncodePrivateKey, LineEnding};
use sdkwork_open_apple::{
    AppStoreEnvironment, AppStoreServerClient, AppleAuthClient, AppleKey, ApplePayMerchantClient,
    parse_apple_pay_payment_token,
};
use sdkwork_open_core::test_support::MockTransport;
use sdkwork_open_core::{Error, Result};

fn test_key_pem() -> Result<(String, SigningKey)> {
    let secret = SecretKey::random(&mut rand::thread_rng());
    let pem = secret
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    let signing_key = SigningKey::from(&secret);
    Ok((pem.to_string(), signing_key))
}

#[test]
fn client_secret_jwt_is_es256_and_verifiable() -> Result<()> {
    let (pem, signing_key) = test_key_pem()?;
    let transport = Arc::new(MockTransport::new());
    let client = AppleAuthClient::new(AppleKey::new("TEAMID", "KEYID", pem), transport)?;
    let secret = client.client_secret("com.example.app", Some(600))?;
    let parts: Vec<&str> = secret.split('.').collect();
    assert_eq!(parts.len(), 3);
    if parts.len() == 3 {
        let header: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0])?)?;
        let claims: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1])?)?;
        assert_eq!(header["alg"], "ES256");
        assert_eq!(header["kid"], "KEYID");
        assert_eq!(claims["iss"], "TEAMID");
        assert_eq!(claims["sub"], "com.example.app");
        let signature = Signature::from_slice(&URL_SAFE_NO_PAD.decode(parts[2])?)
            .map_err(|_| Error::Signature)?;
        signing_key
            .verifying_key()
            .verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &signature)
            .map_err(|_| Error::Signature)?;
    }
    Ok(())
}

#[tokio::test]
async fn apple_token_exchange_posts_form() -> Result<()> {
    let (pem, _signing_key) = test_key_pem()?;
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({
        "access_token": "apple_token",
        "token_type": "Bearer",
        "expires_in": 3600,
        "refresh_token": "apple_refresh",
        "id_token": "id"
    }))?;
    let client = AppleAuthClient::new(AppleKey::new("TEAMID", "KEYID", pem), transport.clone())?;
    let token = client
        .exchange_code("com.example.app", "code_1", "https://example.com/cb")
        .await?;
    assert_eq!(token.access_token, "apple_token");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert_eq!(request.url, "https://appleid.apple.com/auth/token");
    let body = String::from_utf8_lossy(&request.body.unwrap_or_default()).into_owned();
    assert!(body.contains("grant_type=authorization_code"));
    assert!(body.contains("code=code_1"));
    assert!(body.contains("client_secret="));
    Ok(())
}

#[tokio::test]
async fn apple_pay_merchant_validation_posts_session_request() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport
        .push_json(&serde_json::json!({"merchantSession": "session_1", "displayName": "Demo"}))?;
    let client = ApplePayMerchantClient::new("merchant.com.example", "Demo", transport.clone());
    let session = client.request_merchant_session("shop.example.com").await?;
    assert_eq!(session.merchant_session.as_deref(), Some("session_1"));
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(
        request
            .url
            .contains("apple-pay-gateway.apple.com/paymentservices/paymentSession")
    );
    let body: serde_json::Value = serde_json::from_slice(&request.body.unwrap_or_default())?;
    assert_eq!(body["initiativeContext"], "shop.example.com");
    Ok(())
}

#[tokio::test]
async fn app_store_client_uses_sandbox_and_bearer_jwt() -> Result<()> {
    let (pem, _signing_key) = test_key_pem()?;
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"signedTransactionInfo": "signed"}))?;
    let client = AppStoreServerClient::new(
        AppleKey::new("TEAMID", "KEYID", pem),
        "com.example.app",
        AppStoreEnvironment::Sandbox,
        transport.clone(),
    )?;
    let value = client.get_transaction_info("tx_1").await?;
    assert_eq!(value["signedTransactionInfo"], "signed");
    let request = transport.last_request().ok_or(Error::Signature)?;
    assert!(
        request.url.starts_with(
            "https://api.storekit-sandbox.itunes.apple.com/inApps/v1/transactions/tx_1"
        )
    );
    assert!(
        request
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value.starts_with("Bearer "))
    );
    Ok(())
}

#[test]
fn apple_pay_token_envelope_is_parsed() -> Result<()> {
    let value = serde_json::json!({
        "version": "EC_v1",
        "data": "encrypted",
        "signature": "sig",
        "header": {
            "ephemeralPublicKey": "key",
            "publicKeyHash": "hash",
            "transactionId": "tx_1"
        }
    });
    let token = parse_apple_pay_payment_token(&value)?;
    assert_eq!(token.version, "EC_v1");
    assert_eq!(token.header.transaction_id, "tx_1");
    Ok(())
}

fn rsa_keys() -> Result<(String, String)> {
    use rsa::pkcs8::{EncodePrivateKey, EncodePublicKey};
    let mut rng = rand::thread_rng();
    let key = rsa::RsaPrivateKey::new(&mut rng, 2048)
        .map_err(|error| Error::Crypto(error.to_string()))?;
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
async fn apple_id_token_is_verified_with_jwks() -> Result<()> {
    use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey};
    use rsa::signature::{SignatureEncoding, Signer};
    use rsa::traits::PublicKeyParts;
    use sdkwork_open_apple::AppleIdTokenVerifier;
    let (private, public) = rsa_keys()?;
    let public_key = rsa::RsaPublicKey::from_public_key_pem(&public)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    let modulus = URL_SAFE_NO_PAD.encode(public_key.n().to_bytes_be());
    let exponent = URL_SAFE_NO_PAD.encode(public_key.e().to_bytes_be());
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"keys":[{"kid":"kid_1","kty":"RSA","alg":"RS256","n":modulus,"e":exponent}]}))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| Error::Crypto(error.to_string()))?
        .as_secs();
    let header = URL_SAFE_NO_PAD.encode(serde_json::to_vec(
        &serde_json::json!({"alg":"RS256","kid":"kid_1","typ":"JWT"}),
    )?);
    let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&serde_json::json!({"iss":"https://appleid.apple.com","aud":"com.example.app","sub":"apple_user_1","email":"a@example.com","iat":now,"exp":now + 3600}))?);
    let signing_input = format!("{header}.{payload}");
    let key = rsa::RsaPrivateKey::from_pkcs8_pem(&private)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    let signing_key = rsa::pkcs1v15::SigningKey::<sha2::Sha256>::new(key);
    let signature = signing_key.sign(signing_input.as_bytes());
    let token = format!(
        "{signing_input}.{}",
        URL_SAFE_NO_PAD.encode(signature.to_bytes())
    );
    let verifier = AppleIdTokenVerifier::new("com.example.app", transport)
        .with_jwks_url("https://example.com/apple-keys");
    let claims = verifier.verify(&token).await?;
    assert_eq!(claims.sub, "apple_user_1");
    assert_eq!(claims.email.as_deref(), Some("a@example.com"));
    Ok(())
}

//! Integration tests for the Google client.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rsa::RsaPrivateKey;
use rsa::pkcs1v15::{Signature as RsaSignature, VerifyingKey};
use rsa::pkcs8::{DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding};
use rsa::signature::Verifier;
use sdkwork_open_core::test_support::MockTransport;
use sdkwork_open_core::{Error, Query, Result};
use sdkwork_open_google::{
    GoogleApiClient, GoogleOAuthClient, GooglePayTokenization, GoogleServiceAccount,
    parse_google_pay_payment_data,
};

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

#[test]
fn service_account_jwt_has_rs256_signature_and_claims() -> Result<()> {
    let (private, public) = test_keys()?;
    let account = GoogleServiceAccount::new(
        "svc@example.iam.gserviceaccount.com",
        &private,
        &["https://www.googleapis.com/auth/cloud-platform"],
    )?;
    let jwt = account.jwt_assertion(1000, 4600)?;
    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3);
    if parts.len() == 3 {
        let header: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0])?)?;
        let claims: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1])?)?;
        assert_eq!(header["alg"], "RS256");
        assert_eq!(claims["iss"], "svc@example.iam.gserviceaccount.com");
        assert_eq!(claims["aud"], "https://oauth2.googleapis.com/token");
        let signature_bytes = URL_SAFE_NO_PAD.decode(parts[2])?;
        let signature =
            RsaSignature::try_from(signature_bytes.as_slice()).map_err(|_| Error::Signature)?;
        let key = rsa::RsaPublicKey::from_public_key_pem(&public)
            .map_err(|error| Error::Crypto(error.to_string()))?;
        VerifyingKey::<sha2::Sha256>::new(key)
            .verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &signature)
            .map_err(|_| Error::Signature)?;
    }
    Ok(())
}

#[tokio::test]
async fn service_account_api_client_fetches_and_reuses_token() -> Result<()> {
    let (private, _public) = test_keys()?;
    let transport = Arc::new(MockTransport::new());
    transport.push_json(
        &serde_json::json!({"access_token": "gtoken", "expires_in": 3600, "token_type": "Bearer"}),
    )?;
    transport.push_json(&serde_json::json!({"ok": true}))?;
    let account =
        GoogleServiceAccount::new("svc@example.iam.gserviceaccount.com", &private, &["scope"])?;
    let client = GoogleApiClient::with_service_account(
        "https://example.googleapis.com",
        account,
        transport.clone(),
    );
    let value: serde_json::Value = client.get_json("/v1/test", Query::new()).await?;
    assert_eq!(value["ok"], true);
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[0]
            .url
            .ends_with("https://oauth2.googleapis.com/token")
    );
    let token_body =
        String::from_utf8_lossy(&requests[0].body.clone().unwrap_or_default()).into_owned();
    assert!(
        token_body.contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer")
    );
    assert!(
        requests[1]
            .url
            .ends_with("https://example.googleapis.com/v1/test")
    );
    assert!(
        requests[1]
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value == "Bearer gtoken")
    );
    Ok(())
}

#[tokio::test]
async fn oauth_url_contains_pkce_and_scopes() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    let oauth = GoogleOAuthClient::new("client_id", "client_secret", transport);
    let url = oauth.authorize_url(
        "https://example.com/cb",
        "state_1",
        &["openid", "email"],
        Some("challenge_1"),
    )?;
    assert!(url.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
    assert!(url.contains("code_challenge=challenge_1"));
    assert!(url.contains("scope=openid+email"));
    Ok(())
}

#[test]
fn google_pay_payment_data_exposes_gateway_token() -> Result<()> {
    let value = serde_json::json!({
        "apiVersion": 2,
        "apiVersionMinor": 0,
        "paymentMethodData": {
            "type": "CARD",
            "tokenizationData": {
                "type": "PAYMENT_GATEWAY",
                "token": "{\"signature\":\"demo\",\"protocolVersion\":\"ECv2\"}"
            },
            "info": {"cardNetwork": "VISA", "cardDetails": "1111"}
        }
    });
    let data = parse_google_pay_payment_data(&value)?;
    assert_eq!(data.api_version, 2);
    assert_eq!(data.payment_method_data.method_type, "CARD");
    assert!(data.gateway_token().is_some());
    assert!(matches!(
        data.tokenization(),
        GooglePayTokenization::PaymentGateway(_)
    ));
    Ok(())
}

fn rs256_token(private_pem: &str, kid: &str, claims: &serde_json::Value) -> Result<String> {
    use rsa::pkcs8::DecodePrivateKey;
    use rsa::signature::{SignatureEncoding, Signer};
    let header = serde_json::json!({"alg": "RS256", "kid": kid, "typ": "JWT"});
    let header = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?);
    let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims)?);
    let signing_input = format!("{header}.{payload}");
    let key = RsaPrivateKey::from_pkcs8_pem(private_pem)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    let signing_key = rsa::pkcs1v15::SigningKey::<sha2::Sha256>::new(key);
    let signature = signing_key.sign(signing_input.as_bytes());
    Ok(format!(
        "{signing_input}.{}",
        URL_SAFE_NO_PAD.encode(signature.to_bytes())
    ))
}

#[tokio::test]
async fn id_token_is_verified_with_jwks_and_claims() -> Result<()> {
    use rsa::traits::PublicKeyParts;
    use sdkwork_open_google::GoogleIdTokenVerifier;
    let (private, public) = test_keys()?;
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
    let token = rs256_token(
        &private,
        "kid_1",
        &serde_json::json!({"iss":"https://accounts.google.com","aud":"client_id","sub":"user_1","email":"a@example.com","iat":now,"exp":now + 3600}),
    )?;
    let verifier = GoogleIdTokenVerifier::new("client_id", transport)
        .with_jwks_url("https://example.com/jwks");
    let claims = verifier.verify(&token).await?;
    assert_eq!(claims.sub, "user_1");
    assert_eq!(claims.email.as_deref(), Some("a@example.com"));
    Ok(())
}

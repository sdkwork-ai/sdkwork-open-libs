//! RSA-SHA256 signing, verification, authorization headers, and front-end payment params.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use rand::Rng as _;
use rand::distributions::Alphanumeric;
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs1::DecodeRsaPublicKey;
use rsa::pkcs1v15::{Signature as RsaSignature, SigningKey, VerifyingKey};
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use x509_parser::parse_x509_certificate;
use x509_parser::pem::parse_x509_pem;

use crate::error::{Error, Result};

/// Merchant signer for WeChat Pay APIv3.
#[derive(Clone)]
pub struct MerchantSigner {
    mch_id: String,
    serial_no: String,
    key: Arc<RsaPrivateKey>,
}

impl fmt::Debug for MerchantSigner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MerchantSigner")
            .field("mch_id", &self.mch_id)
            .field("serial_no", &self.serial_no)
            .finish_non_exhaustive()
    }
}

impl MerchantSigner {
    /// Loads a PKCS#8 or PKCS#1 RSA private key from PEM.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the private key cannot be parsed.
    pub fn new(
        mch_id: impl Into<String>,
        serial_no: impl Into<String>,
        private_key_pem: &str,
    ) -> Result<Self> {
        let key = RsaPrivateKey::from_pkcs8_pem(private_key_pem)
            .or_else(|_| RsaPrivateKey::from_pkcs1_pem(private_key_pem))
            .map_err(|error| Error::Crypto(format!("invalid merchant private key: {error}")))?;
        Ok(Self {
            mch_id: mch_id.into(),
            serial_no: serial_no.into(),
            key: Arc::new(key),
        })
    }

    /// Returns the signing merchant id (direct `mchid` or partner `sp_mchid`).
    #[must_use]
    pub fn mch_id(&self) -> &str {
        &self.mch_id
    }

    /// Returns the certificate serial number.
    #[must_use]
    pub fn serial_no(&self) -> &str {
        &self.serial_no
    }

    /// Signs an arbitrary message with RSA-SHA256 and returns base64.
    ///
    /// # Errors
    ///
    /// Key parsing errors are reported when the signer is constructed.
    pub fn sign_message(&self, message: &str) -> Result<String> {
        let signing_key = SigningKey::<Sha256>::new((*self.key).clone());
        let signature = signing_key.sign(message.as_bytes());
        Ok(STANDARD.encode(signature.to_bytes()))
    }

    /// Builds the `Authorization` header for an APIv3 request.
    ///
    /// # Errors
    ///
    /// Returns a signing error when the message cannot be signed.
    pub fn authorization_header(
        &self,
        method: &str,
        path_and_query: &str,
        body: &str,
        timestamp: i64,
        nonce: &str,
    ) -> Result<String> {
        let message = format!("{method}\n{path_and_query}\n{timestamp}\n{nonce}\n{body}\n");
        let signature = self.sign_message(&message)?;
        Ok(format!(
            "WECHATPAY2-SHA256-RSA2048 mchid=\"{}\",nonce_str=\"{}\",timestamp=\"{}\",serial_no=\"{}\",signature=\"{}\"",
            self.mch_id, nonce, timestamp, self.serial_no, signature
        ))
    }

    /// Builds JSAPI/mini program invocation parameters.
    ///
    /// # Errors
    ///
    /// Returns a signing error when the parameter string cannot be signed.
    pub fn jsapi_pay_params(
        &self,
        app_id: &str,
        prepay_id: &str,
        timestamp: i64,
        nonce: &str,
    ) -> Result<JsapiPayParams> {
        let package = format!("prepay_id={prepay_id}");
        let message = format!("{app_id}\n{timestamp}\n{nonce}\n{package}\n");
        let pay_sign = self.sign_message(&message)?;
        Ok(JsapiPayParams {
            app_id: app_id.to_string(),
            time_stamp: timestamp.to_string(),
            nonce_str: nonce.to_string(),
            package,
            sign_type: "RSA".to_string(),
            pay_sign,
        })
    }

    /// Builds native APP invocation parameters.
    ///
    /// # Errors
    ///
    /// Returns a signing error when the parameter string cannot be signed.
    pub fn app_pay_params(
        &self,
        app_id: &str,
        partner_id: &str,
        prepay_id: &str,
        timestamp: i64,
        nonce: &str,
    ) -> Result<AppPayParams> {
        let package = "Sign=WXPay";
        let message =
            format!("{app_id}\n{partner_id}\n{prepay_id}\n{package}\n{nonce}\n{timestamp}\n");
        let sign = self.sign_message(&message)?;
        Ok(AppPayParams {
            appid: app_id.to_string(),
            partnerid: partner_id.to_string(),
            prepayid: prepay_id.to_string(),
            package: package.to_string(),
            noncestr: nonce.to_string(),
            timestamp: timestamp.to_string(),
            sign,
        })
    }
}

/// WeChat Pay platform public key verifier.
#[derive(Clone)]
pub struct PlatformVerifier {
    key: Arc<RsaPublicKey>,
}

impl fmt::Debug for PlatformVerifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PlatformVerifier")
            .finish_non_exhaustive()
    }
}

impl PlatformVerifier {
    /// Loads an RSA public key from PKCS#8/SPKI or PKCS#1 PEM.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the public key cannot be parsed.
    pub fn new(public_key_pem: &str) -> Result<Self> {
        let key = RsaPublicKey::from_public_key_pem(public_key_pem)
            .or_else(|_| RsaPublicKey::from_pkcs1_pem(public_key_pem))
            .map_err(|error| Error::Crypto(format!("invalid platform public key: {error}")))?;
        Ok(Self { key: Arc::new(key) })
    }

    /// Loads a verifier from a PEM-encoded X.509 platform certificate, enforcing validity.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Crypto`] when the certificate is malformed, outside its validity window,
    /// or does not contain an RSA public key.
    pub fn from_certificate_pem(certificate_pem: &str) -> Result<Self> {
        let (_, pem) = parse_x509_pem(certificate_pem.as_bytes())
            .map_err(|error| Error::Crypto(format!("invalid platform certificate PEM: {error}")))?;
        let (_, certificate) = parse_x509_certificate(&pem.contents)
            .map_err(|error| Error::Crypto(format!("invalid platform certificate: {error}")))?;
        let now = i64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|error| Error::Crypto(error.to_string()))?
                .as_secs(),
        )
        .map_err(|_| Error::Crypto("system time out of range".to_string()))?;
        let not_before = certificate.validity.not_before.timestamp();
        let not_after = certificate.validity.not_after.timestamp();
        if now < not_before {
            return Err(Error::Crypto(format!(
                "platform certificate is not yet valid (notBefore {not_before})"
            )));
        }
        if now > not_after {
            return Err(Error::Crypto(format!(
                "platform certificate expired at {not_after}; rotate the platform certificate"
            )));
        }
        let key = RsaPublicKey::from_public_key_der(certificate.tbs_certificate.subject_pki.raw)
            .map_err(|error| {
                Error::Crypto(format!("invalid platform certificate public key: {error}"))
            })?;
        Ok(Self { key: Arc::new(key) })
    }

    /// Verifies a base64 RSA-SHA256 signature over `message`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] when the signature is invalid.
    pub fn verify(&self, message: &str, signature_base64: &str) -> Result<()> {
        let bytes = STANDARD.decode(signature_base64)?;
        let signature = RsaSignature::try_from(bytes.as_slice()).map_err(|_| Error::Signature)?;
        let verifying_key = VerifyingKey::<Sha256>::new((*self.key).clone());
        verifying_key
            .verify(message.as_bytes(), &signature)
            .map_err(|_| Error::Signature)
    }
}

/// Generates a random alphanumeric nonce string.
#[must_use]
pub fn generate_nonce(length: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

/// JSAPI/mini program invocation parameters.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsapiPayParams {
    /// App id.
    #[serde(rename = "appId")]
    pub app_id: String,
    /// Timestamp seconds as a string.
    #[serde(rename = "timeStamp")]
    pub time_stamp: String,
    /// Random nonce string.
    #[serde(rename = "nonceStr")]
    pub nonce_str: String,
    /// `prepay_id=...` package.
    pub package: String,
    /// Signature type (`RSA`).
    #[serde(rename = "signType")]
    pub sign_type: String,
    /// RSA signature.
    #[serde(rename = "paySign")]
    pub pay_sign: String,
}

/// Native APP invocation parameters.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppPayParams {
    /// App id.
    pub appid: String,
    /// Merchant id.
    pub partnerid: String,
    /// Prepay id.
    pub prepayid: String,
    /// Package value (`Sign=WXPay`).
    pub package: String,
    /// Nonce string.
    pub noncestr: String,
    /// Timestamp string.
    pub timestamp: String,
    /// RSA signature.
    pub sign: String,
}

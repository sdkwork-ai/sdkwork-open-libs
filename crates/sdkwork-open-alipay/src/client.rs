//! Alipay signed-gateway client, OAuth flows, trade payments, and notify verification.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use chrono::{FixedOffset, Utc};
use rsa::pkcs1::{DecodeRsaPrivateKey, DecodeRsaPublicKey};
use rsa::pkcs1v15::{Signature as RsaSignature, SigningKey, VerifyingKey};
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{RsaPrivateKey, RsaPublicKey};
use sdkwork_open_core::{Error, HttpMethod, HttpRequest, HttpTransport, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::Sha256;
use url::form_urlencoded;

use crate::config::{ALIPAY_AUTH_BASE, AlipayCredentials};
use crate::models::{
    AlipayAppAuthToken, AlipayNotify, AlipayOAuthToken, AlipayTradePagePayRequest,
    AlipayTradePrecreateRequest, AlipayTradePrecreateResponse, AlipayTradeQueryResponse,
    AlipayTradeRefundRequest, AlipayTradeRefundResponse, AlipayUserInfo,
};

/// Builds the request signature content: exclude `sign` and empty values, include `sign_type`.
#[must_use]
pub fn sign_request_content(params: &BTreeMap<String, String>) -> String {
    sorted_content(params, false)
}

/// Builds the asynchronous notification verification content: exclude `sign`, `sign_type`, and empty values.
#[must_use]
pub fn verify_notify_content(params: &BTreeMap<String, String>) -> String {
    sorted_content(params, true)
}

fn sorted_content(params: &BTreeMap<String, String>, exclude_sign_type: bool) -> String {
    let mut pairs: Vec<String> = params
        .iter()
        .filter(|(key, value)| {
            key.as_str() != "sign"
                && !(exclude_sign_type && key.as_str() == "sign_type")
                && !value.trim().is_empty()
        })
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    pairs.sort();
    pairs.join("&")
}

/// Alipay open-platform client.
#[derive(Clone)]
pub struct AlipayClient {
    credentials: AlipayCredentials,
    transport: Arc<dyn HttpTransport>,
    private_key: Arc<RsaPrivateKey>,
    verifier: Option<Arc<RsaPublicKey>>,
}

impl fmt::Debug for AlipayClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AlipayClient")
            .field("app_id", &self.credentials.app_id)
            .field("gateway", &self.credentials.gateway)
            .field("has_verifier", &self.verifier.is_some())
            .finish_non_exhaustive()
    }
}

impl AlipayClient {
    /// Creates a client from credentials and a transport.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] for unsupported sign types and [`Error::Crypto`] for invalid RSA keys.
    pub fn new(credentials: AlipayCredentials, transport: Arc<dyn HttpTransport>) -> Result<Self> {
        if credentials.app_id.is_empty() {
            return Err(Error::Config("Alipay app_id is required".to_string()));
        }
        if credentials.sign_type != "RSA2" {
            return Err(Error::Config(
                "only Alipay RSA2 signing is supported".to_string(),
            ));
        }
        let private_key = load_private_key(&credentials.private_key_pem)?;
        let verifier = credentials
            .alipay_public_key_pem
            .as_deref()
            .map(load_public_key)
            .transpose()?
            .map(Arc::new);
        Ok(Self {
            credentials,
            transport,
            private_key: Arc::new(private_key),
            verifier,
        })
    }

    /// Creates a client with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns configuration, crypto, or transport errors.
    pub fn with_reqwest(credentials: AlipayCredentials) -> Result<Self> {
        let transport: Arc<dyn HttpTransport> =
            Arc::new(sdkwork_open_core::transport::ReqwestTransport::new(
                std::time::Duration::from_secs(15),
            )?);
        Self::new(credentials, transport)
    }

    /// Returns the credentials.
    #[must_use]
    pub fn credentials(&self) -> &AlipayCredentials {
        &self.credentials
    }

    fn timestamp() -> String {
        let now = Utc::now();
        match FixedOffset::east_opt(8 * 3600) {
            Some(offset) => now
                .with_timezone(&offset)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string(),
            None => now.format("%Y-%m-%d %H:%M:%S").to_string(),
        }
    }

    fn sign_content(&self, content: &str) -> Result<String> {
        let signing_key = SigningKey::<Sha256>::new((*self.private_key).clone());
        let signature = signing_key.sign(content.as_bytes());
        Ok(STANDARD.encode(signature.to_bytes()))
    }

    fn verify_content(&self, content: &str, signature: &str) -> Result<bool> {
        let verifier = self.verifier.as_ref().ok_or_else(|| {
            Error::Config("Alipay public key is required to verify signatures".to_string())
        })?;
        verify_with_key(verifier, content, signature)
    }

    fn signed_gateway_params(
        &self,
        method: &str,
        extra: &BTreeMap<String, String>,
        biz_content: Option<&Value>,
    ) -> Result<BTreeMap<String, String>> {
        let mut params = BTreeMap::new();
        params.insert("app_id".to_string(), self.credentials.app_id.clone());
        params.insert("method".to_string(), method.to_string());
        params.insert("format".to_string(), "JSON".to_string());
        params.insert("charset".to_string(), self.credentials.charset.clone());
        params.insert("sign_type".to_string(), self.credentials.sign_type.clone());
        params.insert("timestamp".to_string(), Self::timestamp());
        params.insert("version".to_string(), "1.0".to_string());
        if let Some(app_auth_token) = &self.credentials.app_auth_token {
            params.insert("app_auth_token".to_string(), app_auth_token.clone());
        }
        if let Some(biz_content) = biz_content {
            params.insert(
                "biz_content".to_string(),
                serde_json::to_string(biz_content)?,
            );
        }
        for (key, value) in extra {
            params.insert(key.clone(), value.clone());
        }
        let content = sign_request_content(&params);
        let sign = self.sign_content(&content)?;
        params.insert("sign".to_string(), sign);
        Ok(params)
    }

    async fn execute_signed(&self, params: BTreeMap<String, String>) -> Result<Value> {
        let body = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params.iter())
            .finish();
        let request = HttpRequest::new(HttpMethod::Post, &self.credentials.gateway).raw_body(
            body.into_bytes(),
            "application/x-www-form-urlencoded;charset=utf-8",
        );
        let response = self.transport.send(request).await?;
        if !(200..300).contains(&response.status) {
            return Err(Error::Provider {
                code: "HTTP_ERROR".to_string(),
                message: response.text_lossy().chars().take(512).collect(),
                status: Some(response.status),
            });
        }
        let text = String::from_utf8(response.body)
            .map_err(|_| Error::InvalidResponse("Alipay response is not UTF-8".to_string()))?;
        let raw_map: BTreeMap<String, Box<serde_json::value::RawValue>> =
            match serde_json::from_str(&text) {
                Ok(map) => map,
                Err(_) => return Ok(Value::String(text)),
            };
        let response_key = raw_map
            .keys()
            .find(|key| key.ends_with("_response"))
            .cloned()
            .ok_or_else(|| Error::InvalidResponse("Alipay response node is missing".to_string()))?;
        let response_raw = raw_map
            .get(&response_key)
            .ok_or_else(|| Error::InvalidResponse("Alipay response node is missing".to_string()))?;
        if let (Some(sign_raw), Some(_)) = (raw_map.get("sign"), self.verifier.as_ref()) {
            let sign: String = serde_json::from_str(sign_raw.get())?;
            if !self.verify_content(response_raw.get(), &sign)? {
                return Err(Error::Signature);
            }
        }
        let response: Value = serde_json::from_str(response_raw.get())?;
        check_response(&response_key, &response)?;
        Ok(response)
    }

    /// Calls any Alipay method with a `biz_content` JSON object.
    pub async fn execute(&self, method: &str, biz_content: &Value) -> Result<Value> {
        let params = self.signed_gateway_params(method, &BTreeMap::new(), Some(biz_content))?;
        self.execute_signed(params).await
    }

    /// Calls any Alipay method with additional top-level parameters (for OAuth and user-info APIs).
    pub async fn execute_params(
        &self,
        method: &str,
        extra: BTreeMap<String, String>,
    ) -> Result<Value> {
        let params = self.signed_gateway_params(method, &extra, None)?;
        self.execute_signed(params).await
    }

    /// Calls any Alipay method and decodes the response node into `T`.
    pub async fn execute_typed<T: DeserializeOwned>(
        &self,
        method: &str,
        biz_content: &Value,
    ) -> Result<T> {
        let value = self.execute(method, biz_content).await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Builds the Alipay user OAuth authorization URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when `redirect_uri` or `state` is empty.
    pub fn user_authorize_url(
        &self,
        redirect_uri: &str,
        state: &str,
        scope: Option<&str>,
    ) -> Result<String> {
        if redirect_uri.is_empty() || state.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri and state are required".to_string(),
            ));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("app_id", &self.credentials.app_id);
        query.append_pair("scope", scope.unwrap_or("auth_user"));
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("state", state);
        Ok(format!(
            "{ALIPAY_AUTH_BASE}/oauth2/publicAppAuthorize.htm?{}",
            query.finish()
        ))
    }

    /// Builds the ISV third-party application authorization URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when `redirect_uri` or `state` is empty.
    pub fn app_auth_url(&self, redirect_uri: &str, state: &str) -> Result<String> {
        if redirect_uri.is_empty() || state.is_empty() {
            return Err(Error::InvalidInput(
                "redirect_uri and state are required".to_string(),
            ));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("app_id", &self.credentials.app_id);
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("state", state);
        Ok(format!(
            "{ALIPAY_AUTH_BASE}/oauth2/appToAppAuth.htm?{}",
            query.finish()
        ))
    }

    /// Exchanges a user authorization code for an OAuth token.
    pub async fn exchange_oauth_code(&self, code: &str) -> Result<AlipayOAuthToken> {
        let mut extra = BTreeMap::new();
        extra.insert("grant_type".to_string(), "authorization_code".to_string());
        extra.insert("code".to_string(), code.to_string());
        let value = self
            .execute_params("alipay.system.oauth.token", extra)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Refreshes a user OAuth token.
    pub async fn refresh_oauth_token(&self, refresh_token: &str) -> Result<AlipayOAuthToken> {
        let mut extra = BTreeMap::new();
        extra.insert("grant_type".to_string(), "refresh_token".to_string());
        extra.insert("refresh_token".to_string(), refresh_token.to_string());
        let value = self
            .execute_params("alipay.system.oauth.token", extra)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Reads the Alipay user profile with an OAuth token.
    pub async fn user_info(&self, auth_token: &str) -> Result<AlipayUserInfo> {
        let mut extra = BTreeMap::new();
        extra.insert("auth_token".to_string(), auth_token.to_string());
        let value = self.execute_params("alipay.user.info.share", extra).await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Exchanges an ISV app authorization code for an `app_auth_token`.
    pub async fn exchange_app_auth_code(&self, code: &str) -> Result<AlipayAppAuthToken> {
        let body = serde_json::json!({
            "grant_type": "authorization_code",
            "code": code,
        });
        let value = self.execute("alipay.open.auth.token.app", &body).await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Creates a QR-code payment order.
    pub async fn trade_precreate(
        &self,
        request: &AlipayTradePrecreateRequest,
    ) -> Result<AlipayTradePrecreateResponse> {
        let value = self
            .execute("alipay.trade.precreate", &serde_json::to_value(request)?)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Queries a payment order.
    pub async fn trade_query(&self, out_trade_no: &str) -> Result<AlipayTradeQueryResponse> {
        let value = self
            .execute(
                "alipay.trade.query",
                &serde_json::json!({ "out_trade_no": out_trade_no }),
            )
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Refunds a payment.
    pub async fn trade_refund(
        &self,
        request: &AlipayTradeRefundRequest,
    ) -> Result<AlipayTradeRefundResponse> {
        let value = self
            .execute("alipay.trade.refund", &serde_json::to_value(request)?)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }

    /// Closes a payment order.
    pub async fn trade_close(&self, out_trade_no: &str) -> Result<Value> {
        self.execute(
            "alipay.trade.close",
            &serde_json::json!({ "out_trade_no": out_trade_no }),
        )
        .await
    }

    /// Creates an Alipay trade for a mini program / Alipay app client (returns `trade_no`).
    pub async fn trade_create(
        &self,
        request: &crate::models::AlipayTradeCreateRequest,
    ) -> Result<crate::models::AlipayTradeCreateResponse> {
        let value = self
            .execute("alipay.trade.create", &serde_json::to_value(request)?)
            .await?;
        serde_json::from_value(value).map_err(Error::from)
    }
    fn trade_pay_params(
        &self,
        method: &str,
        request: &AlipayTradePagePayRequest,
        product_code: &str,
        is_app: bool,
    ) -> Result<BTreeMap<String, String>> {
        let biz = serde_json::json!({
            "out_trade_no": request.out_trade_no,
            "total_amount": request.total_amount,
            "subject": request.subject,
            "body": request.body,
            "product_code": product_code,
            "timeout_express": request.timeout_express,
        });
        let mut extra = BTreeMap::new();
        if let Some(notify_url) = &request.notify_url {
            extra.insert("notify_url".to_string(), notify_url.clone());
        }
        if !is_app {
            if let Some(return_url) = &request.return_url {
                extra.insert("return_url".to_string(), return_url.clone());
            }
            if let Some(quit_url) = &request.quit_url {
                extra.insert("quit_url".to_string(), quit_url.clone());
            }
        }
        self.signed_gateway_params(method, &extra, Some(&biz))
    }

    /// Builds a PC browser payment URL (`alipay.trade.page.pay`).
    pub fn trade_page_pay_url(&self, request: &AlipayTradePagePayRequest) -> Result<String> {
        let params = self.trade_pay_params(
            "alipay.trade.page.pay",
            request,
            "FAST_INSTANT_TRADE_PAY",
            false,
        )?;
        Ok(self.gateway_url(&params))
    }

    /// Builds a mobile H5 payment URL (`alipay.trade.wap.pay`).
    pub fn trade_wap_pay_url(&self, request: &AlipayTradePagePayRequest) -> Result<String> {
        let params =
            self.trade_pay_params("alipay.trade.wap.pay", request, "QUICK_WAP_WAY", false)?;
        Ok(self.gateway_url(&params))
    }

    /// Builds the signed order string for the Alipay APP SDK (`alipay.trade.app.pay`).
    pub fn trade_app_pay_string(&self, request: &AlipayTradePagePayRequest) -> Result<String> {
        let params =
            self.trade_pay_params("alipay.trade.app.pay", request, "QUICK_MSECURITY_PAY", true)?;
        Ok(form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params.iter())
            .finish())
    }

    fn gateway_url(&self, params: &BTreeMap<String, String>) -> String {
        let query = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params.iter())
            .finish();
        format!("{}?{query}", self.credentials.gateway)
    }

    /// Verifies an asynchronous notification parameter map.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] when no Alipay public key is configured.
    pub fn verify_notify(&self, params: &BTreeMap<String, String>) -> Result<bool> {
        let Some(signature) = params.get("sign") else {
            return Ok(false);
        };
        let content = verify_notify_content(params);
        self.verify_content(&content, signature)
    }

    /// Verifies and parses an asynchronous notification.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Signature`] when verification fails and [`Error::Config`] when no
    /// Alipay public key is configured.
    pub fn parse_notify(&self, params: &BTreeMap<String, String>) -> Result<AlipayNotify> {
        if !self.verify_notify(params)? {
            return Err(Error::Signature);
        }
        let value = serde_json::to_value(params)?;
        serde_json::from_value(value).map_err(Error::from)
    }
}

/// Loads an Alipay RSA application private key from PKCS#8 or PKCS#1 PEM.
///
/// # Errors
///
/// Returns [`Error::Crypto`] when the PEM is empty or not a valid RSA key.
pub fn load_private_key(pem: &str) -> Result<RsaPrivateKey> {
    let trimmed = pem.trim();
    if trimmed.is_empty() {
        return Err(Error::Crypto(
            "Alipay application private key is empty".to_string(),
        ));
    }
    RsaPrivateKey::from_pkcs8_pem(trimmed)
        .or_else(|_| RsaPrivateKey::from_pkcs1_pem(trimmed))
        .map_err(|_| {
            Error::Crypto("Alipay application private key is not a valid RSA PEM key".to_string())
        })
}

/// Loads an Alipay platform RSA public key from SPKI/PKCS#8 or PKCS#1 PEM.
///
/// # Errors
///
/// Returns [`Error::Crypto`] when the PEM is empty or not a valid RSA public key.
pub fn load_public_key(pem: &str) -> Result<RsaPublicKey> {
    let trimmed = pem.trim();
    if trimmed.is_empty() {
        return Err(Error::Crypto("Alipay public key is empty".to_string()));
    }
    RsaPublicKey::from_public_key_pem(trimmed)
        .or_else(|_| RsaPublicKey::from_pkcs1_pem(trimmed))
        .map_err(|error| Error::Crypto(format!("invalid Alipay public key: {error}")))
}

fn verify_with_key(public_key: &RsaPublicKey, content: &str, signature: &str) -> Result<bool> {
    let signature_bytes = STANDARD.decode(signature)?;
    let signature =
        RsaSignature::try_from(signature_bytes.as_slice()).map_err(|_| Error::Signature)?;
    let verifying_key = VerifyingKey::<Sha256>::new(public_key.clone());
    Ok(verifying_key.verify(content.as_bytes(), &signature).is_ok())
}

/// Verifies raw RSA2 content against a base64 signature with the Alipay public key.
///
/// # Errors
///
/// Returns [`Error::Crypto`] for an invalid public key or [`Error::Signature`] when the
/// base64 signature cannot be decoded into an RSA PKCS#1 v1.5 signature.
pub fn verify_signature(
    alipay_public_key_pem: &str,
    content: &str,
    signature: &str,
) -> Result<bool> {
    let public_key = load_public_key(alipay_public_key_pem)?;
    verify_with_key(&public_key, content, signature)
}

/// Signs raw content with the Alipay application private key (RSA2 / SHA256withRSA).
///
/// # Errors
///
/// Returns a crypto error when the key is invalid.
pub fn sign_content(private_key_pem: &str, content: &str) -> Result<String> {
    let key = load_private_key(private_key_pem)?;
    let signing_key = SigningKey::<Sha256>::new(key);
    let signature = signing_key.sign(content.as_bytes());
    Ok(STANDARD.encode(signature.to_bytes()))
}

/// Signs Alipay request parameters with the application private key (RSA2).
///
/// # Errors
///
/// Returns a crypto error when the key is invalid.
pub fn sign_params(params: &BTreeMap<String, String>, private_key_pem: &str) -> Result<String> {
    sign_content(private_key_pem, &sign_request_content(params))
}

/// Builds a fully signed Alipay gateway request parameter set.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a missing method/app id and crypto errors for a bad key.
pub fn build_signed_request(
    method: &str,
    app_id: &str,
    mut params: BTreeMap<String, String>,
    private_key_pem: &str,
    timestamp: &str,
) -> Result<BTreeMap<String, String>> {
    if method.trim().is_empty() || app_id.trim().is_empty() {
        return Err(Error::InvalidInput(
            "Alipay method and app id are required".to_string(),
        ));
    }
    params.insert("app_id".to_string(), app_id.trim().to_string());
    params.insert("method".to_string(), method.trim().to_string());
    params.insert("format".to_string(), "JSON".to_string());
    params.insert("charset".to_string(), "utf-8".to_string());
    params.insert("sign_type".to_string(), "RSA2".to_string());
    params.insert("timestamp".to_string(), timestamp.to_string());
    params.insert("version".to_string(), "1.0".to_string());
    let sign = sign_params(&params, private_key_pem)?;
    params.insert("sign".to_string(), sign);
    Ok(params)
}

/// Parses a raw `alipay.system.oauth.token` gateway response body.
///
/// # Errors
///
/// Returns provider errors for `error_response` and [`Error::InvalidResponse`] for malformed bodies.
pub fn parse_oauth_token_body(body: &str) -> Result<AlipayOAuthToken> {
    let value: Value = serde_json::from_str(body).map_err(|_| {
        Error::InvalidResponse("Alipay token response is not valid JSON".to_string())
    })?;
    if let Some(error) = value.get("error_response") {
        return Err(provider_error(error));
    }
    let payload = value
        .get("alipay_system_oauth_token_response")
        .ok_or_else(|| {
            Error::InvalidResponse("Alipay token response is missing its payload".to_string())
        })?;
    let access_token = payload
        .get("access_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            Error::InvalidResponse("Alipay token response is missing access_token".to_string())
        })?;
    let user_id = payload
        .get("user_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            Error::InvalidResponse("Alipay token response is missing user_id".to_string())
        })?;
    Ok(AlipayOAuthToken {
        access_token: access_token.to_string(),
        user_id: user_id.to_string(),
        refresh_token: payload
            .get("refresh_token")
            .and_then(Value::as_str)
            .map(str::to_string)
            .filter(|value| !value.is_empty())
            .unwrap_or_default(),
        expires_in: payload
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        re_expires_in: payload
            .get("re_expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        auth_start: payload.get("auth_start").and_then(Value::as_i64),
    })
}

fn check_response(response_key: &str, response: &Value) -> Result<()> {
    if response_key == "error_response" {
        return Err(provider_error(response));
    }
    if let Some(code) = response.get("code").and_then(Value::as_str) {
        if code != "10000" {
            return Err(provider_error(response));
        }
    }
    Ok(())
}

fn provider_error(response: &Value) -> Error {
    let get = |key: &str| response.get(key).and_then(Value::as_str);
    let code = get("sub_code")
        .or_else(|| get("code"))
        .unwrap_or("ALIPAY_ERROR")
        .to_string();
    let message = get("sub_msg")
        .or_else(|| get("msg"))
        .unwrap_or("Alipay API error")
        .to_string();
    Error::Provider {
        code,
        message,
        status: Some(200),
    }
}

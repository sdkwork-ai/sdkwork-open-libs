//! Shared signed HTTP core for WeChat Pay APIv3 clients.

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::de::DeserializeOwned;
use serde_json::Value;

use sdkwork_wechat_protocol::{HttpMethod, HttpRequest, HttpResponse, WechatTransport};

use crate::config::PaymentCredentials;
use crate::error::{Error, Result};
use crate::notify::{
    DecryptedResource, NotificationEnvelope, NotificationHeaders, decrypt_notification_resource,
    verify_notification,
};
use crate::sign::{MerchantSigner, PlatformVerifier, generate_nonce};

/// Shared signed transport, signer, verifier, and APIv3 key.
#[derive(Clone)]
pub(crate) struct PaymentCore {
    transport: Arc<dyn WechatTransport>,
    base_url: String,
    signer: Arc<MerchantSigner>,
    verifier: Option<Arc<PlatformVerifier>>,
    api_v3_key: String,
}

impl fmt::Debug for PaymentCore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PaymentCore")
            .field("base_url", &self.base_url)
            .field("has_verifier", &self.verifier.is_some())
            .finish_non_exhaustive()
    }
}

impl PaymentCore {
    pub(crate) fn new(
        credentials: &PaymentCredentials,
        transport: Arc<dyn WechatTransport>,
    ) -> Result<Self> {
        if credentials.mch_id.is_empty() {
            return Err(Error::Config("merchant id is required".to_string()));
        }
        if credentials.serial_no.is_empty() {
            return Err(Error::Config(
                "merchant certificate serial number is required".to_string(),
            ));
        }
        if credentials.api_v3_key.len() != 32 {
            return Err(Error::Config(
                "APIv3 key must be exactly 32 bytes".to_string(),
            ));
        }
        let signer = Arc::new(MerchantSigner::new(
            credentials.mch_id.clone(),
            credentials.serial_no.clone(),
            &credentials.private_key_pem,
        )?);
        let verifier = credentials
            .platform_public_key_pem
            .as_deref()
            .map(PlatformVerifier::new)
            .transpose()?
            .map(Arc::new);
        Ok(Self {
            transport,
            base_url: credentials.base_url.trim_end_matches('/').to_string(),
            signer,
            verifier,
            api_v3_key: credentials.api_v3_key.clone(),
        })
    }

    pub(crate) fn signer(&self) -> &MerchantSigner {
        &self.signer
    }

    pub(crate) fn parse_notification(
        &self,
        headers: &NotificationHeaders,
        body: &str,
    ) -> Result<NotificationEnvelope> {
        let verifier = self.verifier.as_deref().ok_or_else(|| {
            Error::Config("platform public key is required to verify notifications".to_string())
        })?;
        verify_notification(verifier, headers, body)
    }

    pub(crate) fn decrypt_notification<T: DeserializeOwned>(
        &self,
        envelope: &NotificationEnvelope,
    ) -> Result<DecryptedResource<T>> {
        decrypt_notification_resource::<T>(&self.api_v3_key, &envelope.resource)
    }

    pub(crate) async fn request_ack(
        &self,
        method: HttpMethod,
        path_and_query: &str,
        body: Option<&Value>,
    ) -> Result<()> {
        let _: Value = self.request(method, path_and_query, body).await?;
        Ok(())
    }

    pub(crate) async fn request<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path_and_query: &str,
        body: Option<&Value>,
    ) -> Result<T> {
        let body_text = body
            .map(serde_json::to_string)
            .transpose()?
            .unwrap_or_default();
        let timestamp = unix_timestamp()?;
        let nonce = generate_nonce(32);
        let authorization = self.signer.authorization_header(
            method.as_str(),
            path_and_query,
            &body_text,
            timestamp,
            &nonce,
        )?;
        let url = format!("{}{}", self.base_url, path_and_query);
        let mut request = HttpRequest::new(method, url)
            .header("Authorization", authorization)
            .header("Accept", "application/json")
            .header("User-Agent", "sdkwork-wechat-payment/0.1");
        if body.is_some() {
            request = request.raw_body(body_text.into_bytes(), "application/json");
        }
        let response = self
            .transport
            .send(request)
            .await
            .map_err(|error| match error {
                sdkwork_wechat_protocol::Error::Transport(message) => {
                    Error::Protocol(sdkwork_wechat_protocol::Error::Transport(message))
                }
                other => Error::Protocol(other),
            })?;
        let status = response.status;
        let response_text = String::from_utf8_lossy(&response.body).into_owned();
        if !(200..300).contains(&status) {
            return Err(parse_payment_error(status, &response.body));
        }
        if let Some(verifier) = self.verifier.as_deref() {
            verify_response(verifier, &response, &response_text)?;
        }
        if response.body.is_empty() {
            return serde_json::from_str::<T>("{}").map_err(Error::from);
        }
        serde_json::from_slice(&response.body).map_err(Error::from)
    }

    pub(crate) fn path_segment(value: &str) -> String {
        utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
    }

    pub(crate) fn query_value(value: &str) -> String {
        utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
    }
}

fn verify_response(verifier: &PlatformVerifier, response: &HttpResponse, body: &str) -> Result<()> {
    let timestamp = response
        .header("Wechatpay-Timestamp")
        .ok_or(Error::Signature)?;
    let nonce = response.header("Wechatpay-Nonce").ok_or(Error::Signature)?;
    let signature = response
        .header("Wechatpay-Signature")
        .ok_or(Error::Signature)?;
    let message = format!("{timestamp}\n{nonce}\n{body}\n");
    verifier.verify(&message, signature)
}

fn parse_payment_error(status: u16, body: &[u8]) -> Error {
    if let Ok(value) = serde_json::from_slice::<Value>(body) {
        let code = value
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("HTTP_ERROR")
            .to_string();
        let message = value
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        return Error::Api {
            status,
            code,
            message,
        };
    }
    Error::Api {
        status,
        code: "HTTP_ERROR".to_string(),
        message: truncate(&String::from_utf8_lossy(body), 512),
    }
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut truncated: String = text.chars().take(max_chars).collect();
        truncated.push_str("...");
        truncated
    }
}

pub(crate) fn unix_timestamp() -> Result<i64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_secs()).unwrap_or(i64::MAX))
        .map_err(|error| Error::Clock(error.to_string()))
}

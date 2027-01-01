//! Direct-merchant WeChat Pay APIv3 client.

use std::sync::Arc;

use sdkwork_wechat_protocol::{HttpMethod, WechatTransport};

use crate::config::PaymentCredentials;
use crate::core::{PaymentCore, unix_timestamp};
use crate::error::{Error, Result};
use crate::models::{
    AppRequest, H5Request, H5Response, JsapiRequest, NativeRequest, NativeResponse, PrepayResponse,
    RefundRequest, RefundResponse, TransactionResponse,
};
use crate::notify::{DecryptedResource, NotificationEnvelope, NotificationHeaders};
use crate::sign::{AppPayParams, JsapiPayParams};

const JSAPI_PATH: &str = "/v3/pay/transactions/jsapi";
const NATIVE_PATH: &str = "/v3/pay/transactions/native";
const APP_PATH: &str = "/v3/pay/transactions/app";
const H5_PATH: &str = "/v3/pay/transactions/h5";
const REFUND_PATH: &str = "/v3/refund/domestic/refunds";

/// Direct-merchant WeChat Pay APIv3 client.
#[derive(Clone, Debug)]
pub struct PaymentClient {
    core: PaymentCore,
    app_id: String,
    mch_id: String,
}

impl PaymentClient {
    /// Creates a direct client from merchant credentials and a transport.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] or [`Error::Crypto`] for invalid credentials.
    pub fn new(
        credentials: &PaymentCredentials,
        app_id: impl Into<String>,
        transport: Arc<dyn WechatTransport>,
    ) -> Result<Self> {
        let app_id = app_id.into();
        if app_id.is_empty() {
            return Err(Error::Config("app_id is required".to_string()));
        }
        let core = PaymentCore::new(credentials, transport)?;
        Ok(Self {
            core,
            app_id,
            mch_id: credentials.mch_id.clone(),
        })
    }

    /// Creates a direct client with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns configuration, crypto, or transport errors.
    pub fn with_reqwest(
        credentials: &PaymentCredentials,
        app_id: impl Into<String>,
    ) -> Result<Self> {
        let transport: Arc<dyn WechatTransport> =
            Arc::new(sdkwork_wechat_protocol::transport::ReqwestTransport::new(
                sdkwork_wechat_protocol::WechatConfig::default().timeout,
            )?);
        Self::new(credentials, app_id, transport)
    }

    /// Returns the app id.
    #[must_use]
    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// Returns the merchant id.
    #[must_use]
    pub fn mch_id(&self) -> &str {
        &self.mch_id
    }

    /// Builds JSAPI/mini program invocation parameters.
    ///
    /// # Errors
    ///
    /// Returns a signing error when the parameter string cannot be signed.
    pub fn jsapi_pay_params(
        &self,
        prepay_id: &str,
        timestamp: i64,
        nonce: &str,
    ) -> Result<JsapiPayParams> {
        self.core
            .signer()
            .jsapi_pay_params(&self.app_id, prepay_id, timestamp, nonce)
    }

    /// Builds native APP invocation parameters.
    ///
    /// # Errors
    ///
    /// Returns a signing error when the parameter string cannot be signed.
    pub fn app_pay_params(
        &self,
        prepay_id: &str,
        timestamp: i64,
        nonce: &str,
    ) -> Result<AppPayParams> {
        self.core
            .signer()
            .app_pay_params(&self.app_id, &self.mch_id, prepay_id, timestamp, nonce)
    }

    /// Creates a JSAPI/mini program order.
    pub async fn jsapi_transaction(&self, request: &JsapiRequest) -> Result<PrepayResponse> {
        let body = self.order_body(request)?;
        self.core
            .request(HttpMethod::Post, JSAPI_PATH, Some(&body))
            .await
    }

    /// Creates a Native order.
    pub async fn native_transaction(&self, request: &NativeRequest) -> Result<NativeResponse> {
        let body = self.order_body(request)?;
        self.core
            .request(HttpMethod::Post, NATIVE_PATH, Some(&body))
            .await
    }

    /// Creates an APP order.
    pub async fn app_transaction(&self, request: &AppRequest) -> Result<PrepayResponse> {
        let body = self.order_body(request)?;
        self.core
            .request(HttpMethod::Post, APP_PATH, Some(&body))
            .await
    }

    /// Creates an H5 order.
    pub async fn h5_transaction(&self, request: &H5Request) -> Result<H5Response> {
        let body = self.order_body(request)?;
        self.core
            .request(HttpMethod::Post, H5_PATH, Some(&body))
            .await
    }

    fn order_body<B: serde::Serialize>(&self, request: &B) -> Result<serde_json::Value> {
        let mut body = serde_json::to_value(request)?;
        let object = body.as_object_mut().ok_or_else(|| {
            Error::InvalidInput("order request must serialize to an object".to_string())
        })?;
        object.insert(
            "appid".to_string(),
            serde_json::Value::String(self.app_id.clone()),
        );
        object.insert(
            "mchid".to_string(),
            serde_json::Value::String(self.mch_id.clone()),
        );
        Ok(body)
    }

    /// Queries an order by merchant order number.
    pub async fn query_order(&self, out_trade_no: &str) -> Result<TransactionResponse> {
        let path = format!(
            "/v3/pay/transactions/out-trade-no/{}?mchid={}",
            PaymentCore::path_segment(out_trade_no),
            PaymentCore::query_value(&self.mch_id)
        );
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Queries an order by WeChat transaction id.
    pub async fn query_order_by_transaction_id(
        &self,
        transaction_id: &str,
    ) -> Result<TransactionResponse> {
        let path = format!(
            "/v3/pay/transactions/id/{}?mchid={}",
            PaymentCore::path_segment(transaction_id),
            PaymentCore::query_value(&self.mch_id)
        );
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Closes an unpaid order.
    pub async fn close_order(&self, out_trade_no: &str) -> Result<()> {
        let path = format!(
            "/v3/pay/transactions/out-trade-no/{}/close",
            PaymentCore::path_segment(out_trade_no)
        );
        let body = serde_json::json!({ "mchid": self.mch_id });
        self.core
            .request_ack(HttpMethod::Post, &path, Some(&body))
            .await
    }

    /// Applies for a refund.
    pub async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse> {
        let body = serde_json::to_value(request)?;
        self.core
            .request(HttpMethod::Post, REFUND_PATH, Some(&body))
            .await
    }

    /// Queries a refund by merchant refund number.
    pub async fn query_refund(&self, out_refund_no: &str) -> Result<RefundResponse> {
        let path = format!("{REFUND_PATH}/{}", PaymentCore::path_segment(out_refund_no));
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Calls an arbitrary signed APIv3 endpoint.
    ///
    /// `path_and_query` must start with `/` and contain any query string exactly as sent.
    /// This is the escape hatch for APIv3 services without a typed wrapper.
    pub async fn call_json<T: serde::de::DeserializeOwned>(
        &self,
        method: HttpMethod,
        path_and_query: &str,
        body: Option<&serde_json::Value>,
    ) -> Result<T> {
        self.core.request(method, path_and_query, body).await
    }

    /// Verifies a notification signature and parses the envelope.
    ///
    /// Requires `platform_public_key_pem` in the credentials.
    ///
    /// # Errors
    ///
    /// Returns signature, configuration, or serialization errors.
    pub fn parse_notification(
        &self,
        headers: &NotificationHeaders,
        body: &str,
    ) -> Result<NotificationEnvelope> {
        self.core.parse_notification(headers, body)
    }

    /// Decrypts a notification envelope resource.
    pub fn decrypt_notification<T: serde::de::DeserializeOwned>(
        &self,
        envelope: &NotificationEnvelope,
    ) -> Result<DecryptedResource<T>> {
        self.core.decrypt_notification(envelope)
    }

    /// Returns a fresh Unix timestamp for invocation parameter signing.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Clock`] when the system clock is before the Unix epoch.
    pub fn current_timestamp() -> Result<i64> {
        unix_timestamp()
    }
}

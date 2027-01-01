//! Service-provider (partner) WeChat Pay APIv3 client.

use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use sdkwork_wechat_protocol::{HttpMethod, WechatTransport};

use crate::config::PaymentCredentials;
use crate::core::{PaymentCore, unix_timestamp};
use crate::error::{Error, Result};
use crate::models::{
    H5Response, NativeResponse, PartnerAppRequest, PartnerH5Request, PartnerJsapiRequest,
    PartnerNativeRequest, PrepayResponse, ProfitSharingRequest, ProfitSharingResponse,
    RefundRequest, RefundResponse, TransactionResponse,
};
use crate::notify::{DecryptedResource, NotificationEnvelope, NotificationHeaders};
use crate::sign::JsapiPayParams;

const PARTNER_JSAPI_PATH: &str = "/v3/pay/partner/transactions/jsapi";
const PARTNER_NATIVE_PATH: &str = "/v3/pay/partner/transactions/native";
const PARTNER_APP_PATH: &str = "/v3/pay/partner/transactions/app";
const PARTNER_H5_PATH: &str = "/v3/pay/partner/transactions/h5";
const REFUND_PATH: &str = "/v3/refund/domestic/refunds";
const PROFIT_SHARING_ORDERS_PATH: &str = "/v3/profitsharing/orders";
const PROFIT_SHARING_RETURN_PATH: &str = "/v3/profitsharing/return-orders";
const PROFIT_SHARING_UNFREEZE_PATH: &str = "/v3/profitsharing/orders/unfreeze";
const PROFIT_SHARING_BILL_PATH: &str = "/v3/profitsharing/bills";
const PROFIT_SHARING_RECEIVER_ADD_PATH: &str = "/v3/profitsharing/receivers/add";
const PROFIT_SHARING_RECEIVER_DELETE_PATH: &str = "/v3/profitsharing/receivers/delete";

/// Service-provider (partner) WeChat Pay APIv3 client.
#[derive(Clone, Debug)]
pub struct PartnerPaymentClient {
    core: PaymentCore,
    sp_app_id: String,
    sp_mch_id: String,
}

impl PartnerPaymentClient {
    /// Creates a service-provider client. `credentials.mch_id` is `sp_mchid`.
    ///
    /// # Errors
    ///
    /// Returns configuration or crypto errors for invalid credentials.
    pub fn new(
        credentials: &PaymentCredentials,
        sp_app_id: impl Into<String>,
        transport: Arc<dyn WechatTransport>,
    ) -> Result<Self> {
        let sp_app_id = sp_app_id.into();
        if sp_app_id.is_empty() {
            return Err(Error::Config("sp_app_id is required".to_string()));
        }
        let core = PaymentCore::new(credentials, transport)?;
        Ok(Self {
            core,
            sp_app_id,
            sp_mch_id: credentials.mch_id.clone(),
        })
    }

    /// Creates a service-provider client with the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns configuration, crypto, or transport errors.
    pub fn with_reqwest(
        credentials: &PaymentCredentials,
        sp_app_id: impl Into<String>,
    ) -> Result<Self> {
        let transport: Arc<dyn WechatTransport> =
            Arc::new(sdkwork_wechat_protocol::transport::ReqwestTransport::new(
                sdkwork_wechat_protocol::WechatConfig::default().timeout,
            )?);
        Self::new(credentials, sp_app_id, transport)
    }

    /// Returns `sp_appid`.
    #[must_use]
    pub fn sp_app_id(&self) -> &str {
        &self.sp_app_id
    }

    /// Returns `sp_mchid`.
    #[must_use]
    pub fn sp_mch_id(&self) -> &str {
        &self.sp_mch_id
    }

    /// Builds JSAPI/mini program invocation parameters for the app that invokes payment.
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
        self.core
            .signer()
            .jsapi_pay_params(app_id, prepay_id, timestamp, nonce)
    }

    fn partner_order_body<B: Serialize>(&self, request: &B) -> Result<Value> {
        let mut body = serde_json::to_value(request)?;
        let object = body.as_object_mut().ok_or_else(|| {
            Error::InvalidInput("order request must serialize to an object".to_string())
        })?;
        object.insert(
            "sp_appid".to_string(),
            Value::String(self.sp_app_id.clone()),
        );
        object.insert(
            "sp_mchid".to_string(),
            Value::String(self.sp_mch_id.clone()),
        );
        Ok(body)
    }

    /// Creates a partner JSAPI/mini program order.
    pub async fn jsapi_transaction(&self, request: &PartnerJsapiRequest) -> Result<PrepayResponse> {
        let body = self.partner_order_body(request)?;
        self.core
            .request(HttpMethod::Post, PARTNER_JSAPI_PATH, Some(&body))
            .await
    }

    /// Creates a partner Native order.
    pub async fn native_transaction(
        &self,
        request: &PartnerNativeRequest,
    ) -> Result<NativeResponse> {
        let body = self.partner_order_body(request)?;
        self.core
            .request(HttpMethod::Post, PARTNER_NATIVE_PATH, Some(&body))
            .await
    }

    /// Creates a partner APP order.
    pub async fn app_transaction(&self, request: &PartnerAppRequest) -> Result<PrepayResponse> {
        let body = self.partner_order_body(request)?;
        self.core
            .request(HttpMethod::Post, PARTNER_APP_PATH, Some(&body))
            .await
    }

    /// Creates a partner H5 order.
    pub async fn h5_transaction(&self, request: &PartnerH5Request) -> Result<H5Response> {
        let body = self.partner_order_body(request)?;
        self.core
            .request(HttpMethod::Post, PARTNER_H5_PATH, Some(&body))
            .await
    }

    /// Queries a partner order by merchant order number.
    pub async fn query_order(
        &self,
        out_trade_no: &str,
        sub_mch_id: &str,
    ) -> Result<TransactionResponse> {
        let path = format!(
            "/v3/pay/partner/transactions/out-trade-no/{}?sp_mchid={}&sub_mchid={}",
            PaymentCore::path_segment(out_trade_no),
            PaymentCore::query_value(&self.sp_mch_id),
            PaymentCore::query_value(sub_mch_id)
        );
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Queries a partner order by WeChat transaction id.
    pub async fn query_order_by_transaction_id(
        &self,
        transaction_id: &str,
        sub_mch_id: &str,
    ) -> Result<TransactionResponse> {
        let path = format!(
            "/v3/pay/partner/transactions/id/{}?sp_mchid={}&sub_mchid={}",
            PaymentCore::path_segment(transaction_id),
            PaymentCore::query_value(&self.sp_mch_id),
            PaymentCore::query_value(sub_mch_id)
        );
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Closes a partner order.
    pub async fn close_order(&self, out_trade_no: &str, sub_mch_id: &str) -> Result<()> {
        let path = format!(
            "/v3/pay/partner/transactions/out-trade-no/{}/close",
            PaymentCore::path_segment(out_trade_no)
        );
        let body = serde_json::json!({
            "sp_mchid": self.sp_mch_id,
            "sub_mchid": sub_mch_id,
        });
        self.core
            .request_ack(HttpMethod::Post, &path, Some(&body))
            .await
    }

    /// Applies for a partner refund; `sub_mchid` is added to the request body.
    pub async fn refund(
        &self,
        request: &RefundRequest,
        sub_mch_id: &str,
    ) -> Result<RefundResponse> {
        let mut body = serde_json::to_value(request)?;
        let object = body.as_object_mut().ok_or_else(|| {
            Error::InvalidInput("refund request must serialize to an object".to_string())
        })?;
        object.insert(
            "sub_mchid".to_string(),
            Value::String(sub_mch_id.to_string()),
        );
        self.core
            .request(HttpMethod::Post, REFUND_PATH, Some(&body))
            .await
    }

    /// Queries a partner refund.
    pub async fn query_refund(
        &self,
        out_refund_no: &str,
        sub_mch_id: &str,
    ) -> Result<RefundResponse> {
        let path = format!(
            "{REFUND_PATH}/{}?sub_mchid={}",
            PaymentCore::path_segment(out_refund_no),
            PaymentCore::query_value(sub_mch_id)
        );
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Requests a profit-sharing order.
    pub async fn profit_sharing(
        &self,
        request: &ProfitSharingRequest,
    ) -> Result<ProfitSharingResponse> {
        let body = serde_json::to_value(request)?;
        self.core
            .request(HttpMethod::Post, PROFIT_SHARING_ORDERS_PATH, Some(&body))
            .await
    }

    /// Returns funds from a profit-sharing order.
    pub async fn return_profit_sharing(&self, body: &Value) -> Result<ProfitSharingResponse> {
        self.core
            .request(HttpMethod::Post, PROFIT_SHARING_RETURN_PATH, Some(body))
            .await
    }

    /// Unfreezes remaining funds.
    pub async fn unfreeze_profit_sharing(&self, body: &Value) -> Result<ProfitSharingResponse> {
        self.core
            .request(HttpMethod::Post, PROFIT_SHARING_UNFREEZE_PATH, Some(body))
            .await
    }

    /// Queries a profit-sharing order.
    pub async fn query_profit_sharing(
        &self,
        out_order_no: &str,
        transaction_id: &str,
        sub_mch_id: &str,
    ) -> Result<ProfitSharingResponse> {
        let path = format!(
            "{PROFIT_SHARING_ORDERS_PATH}/{}?sub_mchid={}&transaction_id={}",
            PaymentCore::path_segment(out_order_no),
            PaymentCore::query_value(sub_mch_id),
            PaymentCore::query_value(transaction_id)
        );
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Queries profit-sharing bills.
    pub async fn profit_sharing_bill(
        &self,
        sub_mch_id: &str,
        bill_date: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Value> {
        let path = format!(
            "{PROFIT_SHARING_BILL_PATH}?sub_mchid={}&bill_date={}&limit={}&offset={}",
            PaymentCore::query_value(sub_mch_id),
            PaymentCore::query_value(bill_date),
            limit,
            offset
        );
        self.core.request(HttpMethod::Get, &path, None).await
    }

    /// Adds a profit-sharing receiver.
    pub async fn add_profit_sharing_receiver(&self, body: &Value) -> Result<Value> {
        self.core
            .request(
                HttpMethod::Post,
                PROFIT_SHARING_RECEIVER_ADD_PATH,
                Some(body),
            )
            .await
    }

    /// Deletes a profit-sharing receiver.
    pub async fn delete_profit_sharing_receiver(&self, body: &Value) -> Result<Value> {
        self.core
            .request(
                HttpMethod::Post,
                PROFIT_SHARING_RECEIVER_DELETE_PATH,
                Some(body),
            )
            .await
    }

    /// Calls an arbitrary signed APIv3 endpoint.
    ///
    /// `path_and_query` must start with `/` and contain any query string exactly as sent.
    /// This is the escape hatch for APIv3 services without a typed wrapper.
    pub async fn call_json<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path_and_query: &str,
        body: Option<&Value>,
    ) -> Result<T> {
        self.core.request(method, path_and_query, body).await
    }

    /// Verifies a notification signature and parses the envelope.
    pub fn parse_notification(
        &self,
        headers: &NotificationHeaders,
        body: &str,
    ) -> Result<NotificationEnvelope> {
        self.core.parse_notification(headers, body)
    }

    /// Decrypts a notification envelope resource.
    pub fn decrypt_notification<T: DeserializeOwned>(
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

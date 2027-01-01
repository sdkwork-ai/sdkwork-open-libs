//! Common payment-provider adapter for Alipay.

use std::collections::BTreeMap;

use async_trait::async_trait;
use sdkwork_open_core::Error;
use sdkwork_open_payment::{
    Currency, Money, PaymentError, PaymentIntent, PaymentNotification, PaymentProvider,
    PaymentQuery, PaymentRequest, PaymentScene, PaymentStatus, RefundRequest, RefundResult,
};
use url::form_urlencoded;

use crate::client::AlipayClient;
use crate::models::{
    AlipayTradeCreateRequest, AlipayTradePagePayRequest, AlipayTradePrecreateRequest,
    AlipayTradeRefundRequest,
};

fn provider_error(error: Error) -> PaymentError {
    match error {
        Error::InvalidInput(message) => PaymentError::InvalidInput(message),
        Error::Signature => PaymentError::Verification,
        other => PaymentError::Provider(other.to_string()),
    }
}

fn map_trade_status(status: &str) -> PaymentStatus {
    match status {
        "WAIT_BUYER_PAY" => PaymentStatus::Pending,
        "TRADE_SUCCESS" | "TRADE_FINISHED" => PaymentStatus::Succeeded,
        "TRADE_CLOSED" => PaymentStatus::Cancelled,
        _ => PaymentStatus::Unknown,
    }
}

#[async_trait]
impl PaymentProvider for AlipayClient {
    fn provider(&self) -> &'static str {
        "alipay"
    }

    async fn create_payment(
        &self,
        request: &PaymentRequest,
    ) -> Result<PaymentIntent, PaymentError> {
        if request.out_trade_no.is_empty() || request.amount.amount_minor < 0 {
            return Err(PaymentError::InvalidInput(
                "out_trade_no and a non-negative amount are required".to_string(),
            ));
        }
        let amount = request.amount.to_decimal_string();
        let base = AlipayTradePagePayRequest {
            out_trade_no: request.out_trade_no.clone(),
            total_amount: amount.clone(),
            subject: request.description.clone(),
            return_url: request.return_url.clone(),
            notify_url: Some(request.notify_url.clone()),
            ..AlipayTradePagePayRequest::default()
        };
        match request.scene {
            PaymentScene::QrCode => {
                let precreate = AlipayTradePrecreateRequest {
                    out_trade_no: request.out_trade_no.clone(),
                    total_amount: amount,
                    subject: request.description.clone(),
                    notify_url: Some(request.notify_url.clone()),
                    ..AlipayTradePrecreateRequest::default()
                };
                let response = self
                    .trade_precreate(&precreate)
                    .await
                    .map_err(provider_error)?;
                Ok(PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    qr_code: Some(response.qr_code),
                    ..PaymentIntent::default()
                })
            }
            PaymentScene::WebRedirect => {
                let url = self.trade_page_pay_url(&base).map_err(provider_error)?;
                Ok(PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    pay_url: Some(url),
                    ..PaymentIntent::default()
                })
            }
            PaymentScene::H5 => {
                let url = self.trade_wap_pay_url(&base).map_err(provider_error)?;
                Ok(PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    pay_url: Some(url),
                    ..PaymentIntent::default()
                })
            }
            PaymentScene::MobileApp => {
                let order_string = self.trade_app_pay_string(&base).map_err(provider_error)?;
                Ok(PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    raw: Some(serde_json::json!({ "order_string": order_string })),
                    ..PaymentIntent::default()
                })
            }
            PaymentScene::MiniProgram => {
                let buyer = request.payer_reference.clone().ok_or_else(|| {
                    PaymentError::InvalidInput(
                        "payer_reference (buyer_id) is required for Alipay mini program orders"
                            .to_string(),
                    )
                })?;
                let response = self
                    .trade_create(&AlipayTradeCreateRequest {
                        out_trade_no: request.out_trade_no.clone(),
                        total_amount: amount,
                        subject: request.description.clone(),
                        buyer_id: Some(buyer),
                        buyer_open_id: None,
                        notify_url: Some(request.notify_url.clone()),
                        timeout_express: None,
                    })
                    .await
                    .map_err(provider_error)?;
                Ok(PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    raw: Some(serde_json::json!({ "trade_no": response.trade_no })),
                    ..PaymentIntent::default()
                })
            }
            PaymentScene::WalletToken => Err(PaymentError::UnsupportedScene(format!(
                "Alipay scene {:?} is not implemented by this adapter",
                request.scene
            ))),
        }
    }

    async fn query_payment(&self, out_trade_no: &str) -> Result<PaymentQuery, PaymentError> {
        let response = self
            .trade_query(out_trade_no)
            .await
            .map_err(provider_error)?;
        let amount = Money::parse_decimal(&response.total_amount, Currency::Cny).ok();
        Ok(PaymentQuery {
            provider: self.provider().to_string(),
            out_trade_no: response.out_trade_no,
            status: map_trade_status(&response.trade_status),
            transaction_id: (!response.trade_no.is_empty()).then_some(response.trade_no),
            amount,
            raw: None,
        })
    }

    async fn refund(&self, request: &RefundRequest) -> Result<RefundResult, PaymentError> {
        let refund = AlipayTradeRefundRequest {
            out_trade_no: Some(request.out_trade_no.clone()),
            trade_no: None,
            refund_amount: request.amount.to_decimal_string(),
            out_request_no: Some(request.out_refund_no.clone()),
            refund_reason: request.reason.clone(),
        };
        let response = self.trade_refund(&refund).await.map_err(provider_error)?;
        Ok(RefundResult {
            provider: self.provider().to_string(),
            out_refund_no: request.out_refund_no.clone(),
            status: PaymentStatus::Succeeded,
            refund_id: None,
            raw: Some(serde_json::to_value(response)?),
        })
    }

    async fn verify_notification(
        &self,
        _headers: &[(String, String)],
        body: &str,
    ) -> Result<PaymentNotification, PaymentError> {
        let params: BTreeMap<String, String> = form_urlencoded::parse(body.as_bytes())
            .into_owned()
            .collect();
        let notify = self.parse_notify(&params).map_err(provider_error)?;
        let status = map_trade_status(notify.trade_status.as_deref().unwrap_or_default());
        let amount = notify
            .total_amount
            .as_deref()
            .and_then(|value| Money::parse_decimal(value, Currency::Cny).ok());
        Ok(PaymentNotification {
            provider: self.provider().to_string(),
            event_id: notify
                .notify_id
                .clone()
                .or_else(|| notify.out_trade_no.clone())
                .unwrap_or_default(),
            notification_type: notify
                .notify_type
                .clone()
                .or_else(|| notify.trade_status.clone())
                .unwrap_or_default(),
            out_trade_no: notify.out_trade_no.clone().unwrap_or_default(),
            transaction_id: notify.trade_no.clone(),
            status,
            amount,
            raw: Some(serde_json::to_value(notify)?),
        })
    }
}

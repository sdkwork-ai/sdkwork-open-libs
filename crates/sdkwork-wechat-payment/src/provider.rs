//! Common payment-provider adapter for direct WeChat Pay.

use async_trait::async_trait;
use sdkwork_open_payment::{
    Currency, Money, PaymentError, PaymentIntent, PaymentNotification, PaymentProvider,
    PaymentQuery, PaymentRequest, PaymentScene, PaymentStatus, RefundRequest, RefundResult,
};

use crate::direct::PaymentClient;
use crate::error::Error as WechatPaymentError;
use crate::models::{
    AppRequest, H5Info, H5Request, H5SceneInfo, JsapiRequest, NativeRequest, OrderAmount, Payer,
    RefundAmount, RefundRequest as WechatRefundRequest, TransactionResponse,
};
use crate::notify::NotificationHeaders;

fn provider_error(error: WechatPaymentError) -> PaymentError {
    match error {
        WechatPaymentError::InvalidInput(message) => PaymentError::InvalidInput(message),
        WechatPaymentError::Signature => PaymentError::Verification,
        other => PaymentError::Provider(other.to_string()),
    }
}

fn map_trade_state(state: &str) -> PaymentStatus {
    match state {
        "SUCCESS" => PaymentStatus::Succeeded,
        "NOTPAY" | "USERPAYING" => PaymentStatus::Pending,
        "CLOSED" | "REVOKED" => PaymentStatus::Cancelled,
        "REFUND" => PaymentStatus::Refunded,
        "PAYERROR" => PaymentStatus::Failed,
        _ => PaymentStatus::Unknown,
    }
}

fn map_refund_state(state: Option<&str>) -> PaymentStatus {
    match state.unwrap_or_default() {
        "SUCCESS" => PaymentStatus::Succeeded,
        "PROCESSING" => PaymentStatus::Pending,
        "CLOSED" => PaymentStatus::Cancelled,
        "ABNORMAL" => PaymentStatus::Failed,
        _ => PaymentStatus::Unknown,
    }
}

#[async_trait]
impl PaymentProvider for PaymentClient {
    fn provider(&self) -> &'static str {
        "wechat_pay"
    }

    async fn create_payment(
        &self,
        request: &PaymentRequest,
    ) -> Result<PaymentIntent, PaymentError> {
        if request.amount.currency != Currency::Cny {
            return Err(PaymentError::InvalidInput(
                "WeChat Pay supports CNY only".to_string(),
            ));
        }
        if request.out_trade_no.is_empty() || request.amount.amount_minor < 0 {
            return Err(PaymentError::InvalidInput(
                "out_trade_no and a non-negative amount are required".to_string(),
            ));
        }
        let amount = OrderAmount {
            total: request.amount.amount_minor,
            currency: Some("CNY".to_string()),
        };
        let intent = match request.scene {
            PaymentScene::QrCode => {
                let response = self
                    .native_transaction(&NativeRequest {
                        description: request.description.clone(),
                        out_trade_no: request.out_trade_no.clone(),
                        time_expire: None,
                        attach: None,
                        notify_url: request.notify_url.clone(),
                        goods_tag: None,
                        amount,
                        detail: None,
                        scene_info: None,
                    })
                    .await
                    .map_err(provider_error)?;
                PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    qr_code: Some(response.code_url),
                    ..PaymentIntent::default()
                }
            }
            PaymentScene::H5 => {
                let client_ip = request.client_ip.clone().ok_or_else(|| {
                    PaymentError::InvalidInput(
                        "client_ip is required for WeChat Pay H5 orders".to_string(),
                    )
                })?;
                let response = self
                    .h5_transaction(&H5Request {
                        description: request.description.clone(),
                        out_trade_no: request.out_trade_no.clone(),
                        time_expire: None,
                        attach: None,
                        notify_url: request.notify_url.clone(),
                        goods_tag: None,
                        amount,
                        scene_info: H5SceneInfo {
                            payer_client_ip: client_ip,
                            device_id: None,
                            store_info: None,
                            h5_info: H5Info {
                                scene_type: "Wap".to_string(),
                            },
                        },
                        detail: None,
                        settle_info: None,
                    })
                    .await
                    .map_err(provider_error)?;
                PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    pay_url: Some(response.h5_url),
                    ..PaymentIntent::default()
                }
            }
            PaymentScene::MiniProgram => {
                let openid = request.payer_reference.clone().ok_or_else(|| {
                    PaymentError::InvalidInput(
                        "payer_reference (openid) is required for WeChat Pay mini program orders"
                            .to_string(),
                    )
                })?;
                let response = self
                    .jsapi_transaction(&JsapiRequest {
                        description: request.description.clone(),
                        out_trade_no: request.out_trade_no.clone(),
                        time_expire: None,
                        attach: None,
                        notify_url: request.notify_url.clone(),
                        goods_tag: None,
                        amount,
                        payer: Payer::openid(openid),
                        detail: None,
                        scene_info: None,
                        settle_info: None,
                        support_fapiao: None,
                    })
                    .await
                    .map_err(provider_error)?;
                PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    prepay_id: Some(response.prepay_id),
                    ..PaymentIntent::default()
                }
            }
            PaymentScene::MobileApp => {
                let response = self
                    .app_transaction(&AppRequest {
                        description: request.description.clone(),
                        out_trade_no: request.out_trade_no.clone(),
                        time_expire: None,
                        attach: None,
                        notify_url: request.notify_url.clone(),
                        goods_tag: None,
                        amount,
                        detail: None,
                        scene_info: None,
                        settle_info: None,
                    })
                    .await
                    .map_err(provider_error)?;
                PaymentIntent {
                    provider: self.provider().to_string(),
                    out_trade_no: request.out_trade_no.clone(),
                    status: PaymentStatus::RequiresAction,
                    prepay_id: Some(response.prepay_id),
                    ..PaymentIntent::default()
                }
            }
            PaymentScene::WebRedirect | PaymentScene::WalletToken => {
                return Err(PaymentError::UnsupportedScene(format!(
                    "WeChat Pay scene {:?} is not supported by this adapter",
                    request.scene
                )));
            }
        };
        Ok(intent)
    }

    async fn query_payment(&self, out_trade_no: &str) -> Result<PaymentQuery, PaymentError> {
        let response = self
            .query_order(out_trade_no)
            .await
            .map_err(provider_error)?;
        let amount = response
            .amount
            .as_ref()
            .and_then(|amount| amount.total)
            .map(|total| Money::from_minor(total, Currency::Cny));
        Ok(PaymentQuery {
            provider: self.provider().to_string(),
            out_trade_no: response.out_trade_no,
            status: map_trade_state(response.trade_state.as_deref().unwrap_or_default()),
            transaction_id: response.transaction_id,
            amount,
            raw: None,
        })
    }

    async fn refund(&self, request: &RefundRequest) -> Result<RefundResult, PaymentError> {
        let original = request.original_amount.ok_or_else(|| {
            PaymentError::InvalidInput(
                "original_amount is required for WeChat Pay refunds".to_string(),
            )
        })?;
        if request.amount.currency != Currency::Cny || original.currency != Currency::Cny {
            return Err(PaymentError::InvalidInput(
                "WeChat Pay supports CNY only".to_string(),
            ));
        }
        let response = self
            .refund(&WechatRefundRequest {
                out_trade_no: Some(request.out_trade_no.clone()),
                transaction_id: None,
                out_refund_no: request.out_refund_no.clone(),
                reason: request.reason.clone(),
                notify_url: None,
                funds_account: None,
                amount: RefundAmount {
                    refund: request.amount.amount_minor,
                    total: original.amount_minor,
                    currency: Some("CNY".to_string()),
                },
                goods_detail: None,
                speed: None,
            })
            .await
            .map_err(provider_error)?;
        let raw = serde_json::to_value(&response)?;
        Ok(RefundResult {
            provider: self.provider().to_string(),
            out_refund_no: request.out_refund_no.clone(),
            status: map_refund_state(response.status.as_deref()),
            refund_id: (!response.refund_id.is_empty()).then_some(response.refund_id),
            raw: Some(raw),
        })
    }

    async fn verify_notification(
        &self,
        headers: &[(String, String)],
        body: &str,
    ) -> Result<PaymentNotification, PaymentError> {
        let headers =
            NotificationHeaders::from_pairs(headers).map_err(|_| PaymentError::Verification)?;
        let envelope = self
            .parse_notification(&headers, body)
            .map_err(provider_error)?;
        let decrypted = self
            .decrypt_notification::<TransactionResponse>(&envelope)
            .map_err(provider_error)?;
        let transaction = decrypted.data;
        let amount = transaction
            .amount
            .as_ref()
            .and_then(|amount| amount.total)
            .map(|total| Money::from_minor(total, Currency::Cny));
        let raw = serde_json::to_value(&transaction)?;
        Ok(PaymentNotification {
            provider: self.provider().to_string(),
            event_id: envelope.id,
            notification_type: envelope.event_type,
            out_trade_no: transaction.out_trade_no,
            transaction_id: transaction.transaction_id,
            status: map_trade_state(transaction.trade_state.as_deref().unwrap_or_default()),
            amount,
            raw: Some(raw),
        })
    }
}

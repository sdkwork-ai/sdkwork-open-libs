//! Video channel local-life (本地生活) product, voucher, order, funds, and after-sale APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const PRODUCT_ADD_PATH: &str = "/channels/ec/product/locallife/add";
const PRODUCT_LISTING_PATH: &str = "/channels/ec/product/listing";
const PRODUCT_CANCEL_AUDIT_PATH: &str = "/channels/ec/product/audit/cancel";
const PRODUCT_LIST_PATH: &str = "/channels/ec/product/locallife/list/get";
const PRODUCT_GET_PATH: &str = "/channels/ec/product/locallife/get";
const PRODUCT_AUDITFREE_PATH: &str = "/channels/ec/product/locallife/auditfree";
const PRODUCT_UPDATE_PATH: &str = "/channels/ec/product/locallife/update";
const PRODUCT_DELISTING_PATH: &str = "/channels/ec/product/delisting";
const PRODUCT_DELETE_PATH: &str = "/channels/ec/product/delete";
const VOUCHER_CODE_UPLOAD_PATH: &str = "/channels/ec/voucher/codes/upload";
const PRODUCT_STOCK_UPDATE_PATH: &str = "/channels/ec/product/stock/update";
const ORDER_GET_PATH: &str = "/channels/ec/order/get";
const VOUCHER_GET_PATH: &str = "/channels/ec/voucher/get";
const VOUCHER_GET_LIST_PATH: &str = "/channels/ec/voucher/get_list";
const VOUCHER_CONSUME_PATH: &str = "/channels/ec/voucher/consume";
const VOUCHER_REVOKE_PATH: &str = "/channels/ec/voucher/revoke";
const FUNDS_FLOW_LIST_PATH: &str = "/channels/ec/funds/getfundsflowlist";
const VOUCHER_BILL_LIST_PATH: &str = "/channels/ec/voucher/get_bill_list";
const AFTERSALE_GET_PATH: &str = "/channels/ec/aftersale/getaftersaleorder";

/// Request carrying a platform product id.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProductIdRequest {
    /// Platform product id.
    pub product_id: String,
}

/// Local product list request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LocalProductListRequest {
    /// Product status filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// Page size (default 10, at most 30).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Cursor from the previous response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_key: Option<String>,
}

/// Local product list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LocalProductListResponse {
    /// Product ids.
    #[serde(default)]
    pub product_ids: Vec<String>,
    /// Next cursor.
    #[serde(default)]
    pub next_key: Option<String>,
    /// Total number of products.
    #[serde(default)]
    pub total_num: i64,
}

/// Request to upload voucher codes.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UploadVoucherCodesRequest {
    /// Product id.
    pub product_id: String,
    /// Sku id.
    pub sku_id: String,
    /// Voucher codes (at most 200, alphanumeric, at most 48 characters each).
    pub codes: Vec<String>,
}

/// Voucher code upload response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UploadVoucherCodesResponse {
    /// Product id.
    #[serde(default)]
    pub product_id: String,
    /// Deduplicated code count.
    #[serde(default)]
    pub total_count: i64,
    /// Successful upload count.
    #[serde(default)]
    pub success_count: i64,
    /// Successful codes.
    #[serde(default)]
    pub success_codes: Vec<String>,
    /// Failed codes.
    #[serde(default)]
    pub fail_codes: Vec<Value>,
}

/// Request carrying an order id.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OrderIdRequest {
    /// Order id.
    pub order_id: String,
}

/// Request carrying an after-sale order id.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AfterSaleOrderRequest {
    /// After-sale order id.
    pub after_sale_order_id: String,
}

/// Funds flow query.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FundsFlowListRequest {
    /// Page number starting at 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// Page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Pagination cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_key: Option<String>,
    /// Start Unix timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    /// End Unix timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    /// Transaction id filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

/// Video channel local-life API.
#[derive(Clone, Debug)]
pub struct LocalLifeApi {
    app: WechatApp,
}

impl LocalLifeApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Adds a local-life group-buy product with an explicit body.
    pub async fn add_product(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(PRODUCT_ADD_PATH, Query::new(), body)
            .await
    }

    /// Lists a product.
    pub async fn list_product(&self, request: &ProductIdRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(PRODUCT_LISTING_PATH, Query::new(), request)
            .await
    }

    /// Cancels a product audit.
    pub async fn cancel_product_audit(&self, request: &ProductIdRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(PRODUCT_CANCEL_AUDIT_PATH, Query::new(), request)
            .await
    }

    /// Lists local-life products.
    pub async fn get_product_list(
        &self,
        request: &LocalProductListRequest,
    ) -> Result<LocalProductListResponse> {
        self.app
            .api()
            .post(PRODUCT_LIST_PATH, Query::new(), request)
            .await
    }

    /// Gets a local-life product.
    pub async fn get_product(&self, request: &ProductIdRequest) -> Result<Value> {
        self.app
            .api()
            .post(PRODUCT_GET_PATH, Query::new(), request)
            .await
    }

    /// Updates a group-buy product without audit.
    pub async fn audit_free_update(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(PRODUCT_AUDITFREE_PATH, Query::new(), body)
            .await
    }

    /// Updates a group-buy product.
    pub async fn update_product(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(PRODUCT_UPDATE_PATH, Query::new(), body)
            .await
    }

    /// Delists a product.
    pub async fn delist_product(&self, request: &ProductIdRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(PRODUCT_DELISTING_PATH, Query::new(), request)
            .await
    }

    /// Deletes a product.
    pub async fn delete_product(&self, request: &ProductIdRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(PRODUCT_DELETE_PATH, Query::new(), request)
            .await
    }

    /// Uploads voucher codes.
    pub async fn upload_voucher_codes(
        &self,
        request: &UploadVoucherCodesRequest,
    ) -> Result<UploadVoucherCodesResponse> {
        self.app
            .api()
            .post(VOUCHER_CODE_UPLOAD_PATH, Query::new(), request)
            .await
    }

    /// Quickly updates stock.
    pub async fn update_stock(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(PRODUCT_STOCK_UPDATE_PATH, Query::new(), body)
            .await
    }

    /// Gets order details.
    pub async fn get_order(&self, request: &OrderIdRequest) -> Result<Value> {
        self.app
            .api()
            .post(ORDER_GET_PATH, Query::new(), request)
            .await
    }

    /// Gets a user voucher.
    pub async fn get_voucher(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(VOUCHER_GET_PATH, Query::new(), body)
            .await
    }

    /// Lists user vouchers.
    pub async fn get_voucher_list(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(VOUCHER_GET_LIST_PATH, Query::new(), body)
            .await
    }

    /// Consumes user vouchers.
    pub async fn consume_voucher(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(VOUCHER_CONSUME_PATH, Query::new(), body)
            .await
    }

    /// Revokes a consumed voucher.
    pub async fn revoke_voucher(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(VOUCHER_REVOKE_PATH, Query::new(), body)
            .await
    }

    /// Lists funds flows.
    pub async fn get_funds_flow_list(&self, request: &FundsFlowListRequest) -> Result<Value> {
        self.app
            .api()
            .post(FUNDS_FLOW_LIST_PATH, Query::new(), request)
            .await
    }

    /// Lists voucher bills.
    pub async fn get_voucher_bill_list(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(VOUCHER_BILL_LIST_PATH, Query::new(), body)
            .await
    }

    /// Gets an after-sale order.
    pub async fn get_after_sale_order(&self, request: &AfterSaleOrderRequest) -> Result<Value> {
        self.app
            .api()
            .post(AFTERSALE_GET_PATH, Query::new(), request)
            .await
    }
}

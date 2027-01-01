//! Video channel window (橱窗) product APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const ADD_PATH: &str = "/channels/ec/window/product/add";
const GET_PATH: &str = "/channels/ec/window/product/get";
const LIST_PATH: &str = "/channels/ec/window/product/list/get";
const OFF_PATH: &str = "/channels/ec/window/product/off";

/// Request to add a product to the window.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AddWindowProductRequest {
    /// Window product id.
    pub product_id: u64,
    /// App id of the shop that owns the product.
    pub appid: String,
    /// Whether to hide the product on the personal window page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_hide_for_window: Option<bool>,
}

/// Request to read one window product.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GetWindowProductRequest {
    /// Window product id.
    pub product_id: String,
    /// App id of the shop that owns the product.
    pub appid: String,
    /// Whether to query affiliate (带货) products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_cps_product: Option<bool>,
}

/// Request to list window products.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GetWindowProductListRequest {
    /// Filter by shop app id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appid: Option<String>,
    /// Filter by branch id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_id: Option<u64>,
    /// Page size (at most 200).
    pub page_size: u32,
    /// Page index starting from 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_index: Option<u32>,
    /// Cursor from the previous response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_buffer: Option<String>,
    /// Whether to return the total count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_total_num: Option<bool>,
    /// Whether to only query affiliate products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_cps_product: Option<bool>,
}

/// Request to remove a product from the window.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OffWindowProductRequest {
    /// Window product id.
    pub product_id: String,
    /// App id of the shop that owns the product.
    pub appid: String,
}

/// Video channel window API.
#[derive(Clone, Debug)]
pub struct WindowApi {
    app: WechatApp,
}

impl WindowApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Adds a product to the window.
    pub async fn add_window_product(&self, request: &AddWindowProductRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(ADD_PATH, Query::new(), request)
            .await
    }

    /// Gets window product details.
    pub async fn get_window_product(&self, request: &GetWindowProductRequest) -> Result<Value> {
        self.app.api().post(GET_PATH, Query::new(), request).await
    }

    /// Lists products already added to the window.
    pub async fn get_window_product_list(
        &self,
        request: &GetWindowProductListRequest,
    ) -> Result<Value> {
        self.app.api().post(LIST_PATH, Query::new(), request).await
    }

    /// Removes a product from the window.
    pub async fn off_window_product(&self, request: &OffWindowProductRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(OFF_PATH, Query::new(), request)
            .await
    }
}

//! Video channel commerce compass APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const FINDER_OVERALL_PATH: &str = "/channels/ec/compass/finder/overall/get";
const FINDER_PRODUCT_DATA_PATH: &str = "/channels/ec/compass/finder/product/data/get";
const FINDER_PRODUCT_LIST_PATH: &str = "/channels/ec/compass/finder/product/list/get";
const FINDER_SALE_PROFILE_PATH: &str = "/channels/ec/compass/finder/sale/profile/data/get";

/// Date request (`YYYYMMDD`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DateRequest {
    /// Date in `YYYYMMDD` format.
    pub ds: String,
}

/// Overall commerce overview response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FinderOverallResponse {
    /// Overview data (GMV fields in fen).
    #[serde(default)]
    pub data: Option<Value>,
}

/// Video channel commerce compass API.
#[derive(Clone, Debug)]
pub struct CompassApi {
    app: WechatApp,
}

impl CompassApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Gets the overall commerce overview.
    pub async fn get_finder_overall(&self, request: &DateRequest) -> Result<FinderOverallResponse> {
        self.app
            .api()
            .post(FINDER_OVERALL_PATH, Query::new(), request)
            .await
    }

    /// Gets sold-product data.
    pub async fn get_finder_product_data(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(FINDER_PRODUCT_DATA_PATH, Query::new(), body)
            .await
    }

    /// Lists sold products.
    pub async fn get_finder_product_list(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(FINDER_PRODUCT_LIST_PATH, Query::new(), body)
            .await
    }

    /// Gets buyer profile data.
    pub async fn get_finder_sale_profile_data(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(FINDER_SALE_PROFILE_PATH, Query::new(), body)
            .await
    }
}

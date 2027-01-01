//! Video channel leads (留资) APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const INFO_BY_REQUEST_ID_PATH: &str = "/channels/leads/get_leads_info_by_request_id";
const INFO_BY_COMPONENT_ID_PATH: &str = "/channels/leads/get_leads_info_by_component_id";
const REQUEST_ID_PATH: &str = "/channels/leads/get_leads_request_id";
const COMPONENT_PROMOTE_RECORD_PATH: &str = "/channels/leads/get_leads_component_promote_record";
const COMPONENT_ID_PATH: &str = "/channels/leads/get_leads_component_id";

/// Request for leads request ids.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GetLeadsRequestIdRequest {
    /// Leads component id.
    pub leads_component_id: String,
    /// Cursor from the previous response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_buffer: Option<String>,
}

/// Leads request id list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LeadsRequestIdResponse {
    /// Request entries.
    #[serde(default)]
    pub item: Vec<Value>,
    /// Next cursor.
    #[serde(default)]
    pub last_buffer: Option<String>,
    /// Whether more leads remain.
    #[serde(default)]
    pub continue_flag: bool,
}

/// Video channel leads API.
#[derive(Clone, Debug)]
pub struct LeadsApi {
    app: WechatApp,
}

impl LeadsApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Gets leads information by live session request id.
    pub async fn get_info_by_request_id(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(INFO_BY_REQUEST_ID_PATH, Query::new(), body)
            .await
    }

    /// Gets leads information by time and component id.
    pub async fn get_info_by_component_id(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(INFO_BY_COMPONENT_ID_PATH, Query::new(), body)
            .await
    }

    /// Lists leads request ids.
    pub async fn get_request_id(
        &self,
        request: &GetLeadsRequestIdRequest,
    ) -> Result<LeadsRequestIdResponse> {
        self.app
            .api()
            .post(REQUEST_ID_PATH, Query::new(), request)
            .await
    }

    /// Gets the promotion record of a leads component.
    pub async fn get_component_promote_record(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(COMPONENT_PROMOTE_RECORD_PATH, Query::new(), body)
            .await
    }

    /// Lists leads component ids.
    pub async fn get_component_id(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(COMPONENT_ID_PATH, Query::new(), body)
            .await
    }
}

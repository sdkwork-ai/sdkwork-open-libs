//! Video channel live-record, live-dashboard, and Finder account APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const LIVE_RECORD_LIST_PATH: &str = "/channels/ec/finderlive/getfinderliverecordlist";
const LIVE_NOTICE_LIST_PATH: &str = "/channels/ec/finderlive/getfinderlivenoticerecordlist";
const FINDER_ATTR_PATH: &str = "/channels/finderlive/get_finder_attr_by_appid";
const FINDER_LIVE_DATA_PATH: &str = "/channels/finderlive/get_finder_live_data_list";
const FINDER_LIVE_LEADS_PATH: &str = "/channels/finderlive/get_finder_live_leads_data";
const DASHBOARD_LIVE_LIST_PATH: &str = "/channels/livedashboard/getlivelist";
const DASHBOARD_LIVE_DATA_PATH: &str = "/channels/livedashboard/getlivedata";

/// One live record.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FinderLiveRecord {
    /// Live id.
    #[serde(default)]
    pub export_id: String,
    /// Live description.
    #[serde(default)]
    pub description: String,
    /// Cover URL.
    #[serde(default)]
    pub cover_url: String,
    /// Finder nickname.
    #[serde(default)]
    pub nickname: String,
    /// Finder avatar URL.
    #[serde(default)]
    pub head_url: String,
}

/// Live record list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FinderLiveRecordListResponse {
    /// Live records.
    #[serde(default)]
    pub live_list: Vec<FinderLiveRecord>,
}

/// Live notice record list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FinderLiveNoticeListResponse {
    /// Notice records; structure follows the official `live_notice_list` payload.
    #[serde(default)]
    pub live_notice_list: Value,
}

/// Video channel live API.
#[derive(Clone, Debug)]
pub struct LiveApi {
    app: WechatApp,
}

impl LiveApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Returns current Finder live records.
    pub async fn get_finder_live_record_list(&self) -> Result<FinderLiveRecordListResponse> {
        self.app
            .api()
            .post(LIVE_RECORD_LIST_PATH, Query::new(), &serde_json::json!({}))
            .await
    }

    /// Returns current Finder live notice records.
    pub async fn get_finder_live_notice_record_list(&self) -> Result<FinderLiveNoticeListResponse> {
        self.app
            .api()
            .post(LIVE_NOTICE_LIST_PATH, Query::new(), &serde_json::json!({}))
            .await
    }

    /// Gets Finder account attributes by app id.
    pub async fn get_finder_attr_by_appid(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(FINDER_ATTR_PATH, Query::new(), body)
            .await
    }

    /// Gets live data details for leads.
    pub async fn get_finder_live_data_list(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(FINDER_LIVE_DATA_PATH, Query::new(), body)
            .await
    }

    /// Gets collected leads count for the account.
    pub async fn get_finder_live_leads_data(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(FINDER_LIVE_LEADS_PATH, Query::new(), body)
            .await
    }

    /// Gets the live dashboard list.
    pub async fn get_dashboard_live_list(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(DASHBOARD_LIVE_LIST_PATH, Query::new(), body)
            .await
    }

    /// Gets live dashboard data.
    pub async fn get_dashboard_live_data(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(DASHBOARD_LIVE_DATA_PATH, Query::new(), body)
            .await
    }
}

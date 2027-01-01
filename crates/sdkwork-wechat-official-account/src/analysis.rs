//! Official account data-analysis APIs (data cube).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Error, Query, Result, WechatApp};

const USER_SUMMARY_PATH: &str = "/datacube/getusersummary";
const USER_CUMULATE_PATH: &str = "/datacube/getusercumulate";
const ARTICLE_SUMMARY_PATH: &str = "/datacube/getarticlesummary";
const ARTICLE_TOTAL_PATH: &str = "/datacube/getarticletotal";
const USER_READ_PATH: &str = "/datacube/getuserread";
const USER_READ_HOUR_PATH: &str = "/datacube/getuserreadhour";
const USER_SHARE_PATH: &str = "/datacube/getusershare";
const USER_SHARE_HOUR_PATH: &str = "/datacube/getusersharehour";
const ARTICLE_READ_PATH: &str = "/datacube/getarticleread";
const ARTICLE_SHARE_PATH: &str = "/datacube/getarticleshare";
const BIZ_SUMMARY_PATH: &str = "/datacube/getbizsummary";
const ARTICLE_TOTAL_DETAIL_PATH: &str = "/datacube/getarticletotaldetail";
const UPSTREAM_MSG_PATH: &str = "/datacube/getupstreammsg";
const UPSTREAM_MSG_WEEK_PATH: &str = "/datacube/getupstreammsgweek";
const UPSTREAM_MSG_MONTH_PATH: &str = "/datacube/getupstreammsgmonth";
const UPSTREAM_MSG_HOUR_PATH: &str = "/datacube/getupstreammsghour";
const UPSTREAM_MSG_DIST_PATH: &str = "/datacube/getupstreammsgdist";
const UPSTREAM_MSG_DIST_WEEK_PATH: &str = "/datacube/getupstreammsgdistweek";
const UPSTREAM_MSG_DIST_MONTH_PATH: &str = "/datacube/getupstreammsgdistmonth";
const INTERFACE_SUMMARY_PATH: &str = "/datacube/getinterfacesummary";
const INTERFACE_SUMMARY_HOUR_PATH: &str = "/datacube/getinterfacesummaryhour";

/// Inclusive date range in `YYYY-MM-DD` format for official account statistics.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DateRange {
    /// Start date (`YYYY-MM-DD`).
    pub begin_date: String,
    /// End date (`YYYY-MM-DD`).
    pub end_date: String,
}

impl DateRange {
    /// Creates a validated date range.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when a date is not `YYYY-MM-DD`.
    pub fn new(begin_date: impl Into<String>, end_date: impl Into<String>) -> Result<Self> {
        let begin_date = begin_date.into();
        let end_date = end_date.into();
        if !is_iso_date(&begin_date) {
            return Err(Error::InvalidInput(
                "begin_date must be YYYY-MM-DD".to_string(),
            ));
        }
        if !is_iso_date(&end_date) {
            return Err(Error::InvalidInput(
                "end_date must be YYYY-MM-DD".to_string(),
            ));
        }
        Ok(Self {
            begin_date,
            end_date,
        })
    }
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

/// Generic `{ list: [...] }` data-cube response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DataCubeList<T> {
    /// Time-ordered result entries.
    #[serde(default)]
    pub list: Vec<T>,
}

/// User summary entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserSummaryData {
    /// Reference date.
    #[serde(default)]
    pub ref_date: String,
    /// Growth source.
    #[serde(default)]
    pub user_source: i64,
    /// New users.
    #[serde(default)]
    pub new_user: i64,
    /// Cancelled users.
    #[serde(default)]
    pub cancel_user: i64,
}

/// Cumulative user entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserCumulateData {
    /// Reference date.
    #[serde(default)]
    pub ref_date: String,
    /// Cumulative users.
    #[serde(default)]
    pub cumulate_user: i64,
}

/// Official account data-analysis API.
#[derive(Clone, Debug)]
pub struct AnalysisApi {
    app: WechatApp,
}

impl AnalysisApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    async fn post_range(&self, path: &str, range: &DateRange) -> Result<Value> {
        self.app.api().post(path, Query::new(), range).await
    }

    /// User growth summary.
    pub async fn get_user_summary(
        &self,
        range: &DateRange,
    ) -> Result<DataCubeList<UserSummaryData>> {
        self.app
            .api()
            .post(USER_SUMMARY_PATH, Query::new(), range)
            .await
    }

    /// Cumulative users.
    pub async fn get_user_cumulate(
        &self,
        range: &DateRange,
    ) -> Result<DataCubeList<UserCumulateData>> {
        self.app
            .api()
            .post(USER_CUMULATE_PATH, Query::new(), range)
            .await
    }

    /// Daily article broadcast summary.
    pub async fn get_article_summary(&self, range: &DateRange) -> Result<Value> {
        self.post_range(ARTICLE_SUMMARY_PATH, range).await
    }

    /// Total per-article broadcast data.
    pub async fn get_article_total(&self, range: &DateRange) -> Result<Value> {
        self.post_range(ARTICLE_TOTAL_PATH, range).await
    }

    /// Article read overview.
    pub async fn get_user_read(&self, range: &DateRange) -> Result<Value> {
        self.post_range(USER_READ_PATH, range).await
    }

    /// Hourly article read data.
    pub async fn get_user_read_hour(&self, range: &DateRange) -> Result<Value> {
        self.post_range(USER_READ_HOUR_PATH, range).await
    }

    /// Article share overview.
    pub async fn get_user_share(&self, range: &DateRange) -> Result<Value> {
        self.post_range(USER_SHARE_PATH, range).await
    }

    /// Hourly article share data.
    pub async fn get_user_share_hour(&self, range: &DateRange) -> Result<Value> {
        self.post_range(USER_SHARE_HOUR_PATH, range).await
    }

    /// Daily reading data for published content.
    pub async fn get_article_read(&self, range: &DateRange) -> Result<Value> {
        self.post_range(ARTICLE_READ_PATH, range).await
    }

    /// Daily sharing data for published content.
    pub async fn get_article_share(&self, range: &DateRange) -> Result<Value> {
        self.post_range(ARTICLE_SHARE_PATH, range).await
    }

    /// Published-content summary.
    pub async fn get_biz_summary(&self, range: &DateRange) -> Result<Value> {
        self.post_range(BIZ_SUMMARY_PATH, range).await
    }

    /// Per-article publication details.
    pub async fn get_article_total_detail(&self, range: &DateRange) -> Result<Value> {
        self.post_range(ARTICLE_TOTAL_DETAIL_PATH, range).await
    }

    /// Message-send summary.
    pub async fn get_upstream_msg(&self, range: &DateRange) -> Result<Value> {
        self.post_range(UPSTREAM_MSG_PATH, range).await
    }

    /// Weekly message-send data.
    pub async fn get_upstream_msg_week(&self, range: &DateRange) -> Result<Value> {
        self.post_range(UPSTREAM_MSG_WEEK_PATH, range).await
    }

    /// Monthly message-send data.
    pub async fn get_upstream_msg_month(&self, range: &DateRange) -> Result<Value> {
        self.post_range(UPSTREAM_MSG_MONTH_PATH, range).await
    }

    /// Hourly message-send data.
    pub async fn get_upstream_msg_hour(&self, range: &DateRange) -> Result<Value> {
        self.post_range(UPSTREAM_MSG_HOUR_PATH, range).await
    }

    /// Message-send distribution.
    pub async fn get_upstream_msg_dist(&self, range: &DateRange) -> Result<Value> {
        self.post_range(UPSTREAM_MSG_DIST_PATH, range).await
    }

    /// Weekly message-send distribution.
    pub async fn get_upstream_msg_dist_week(&self, range: &DateRange) -> Result<Value> {
        self.post_range(UPSTREAM_MSG_DIST_WEEK_PATH, range).await
    }

    /// Monthly message-send distribution.
    pub async fn get_upstream_msg_dist_month(&self, range: &DateRange) -> Result<Value> {
        self.post_range(UPSTREAM_MSG_DIST_MONTH_PATH, range).await
    }

    /// Passive-reply summary.
    pub async fn get_interface_summary(&self, range: &DateRange) -> Result<Value> {
        self.post_range(INTERFACE_SUMMARY_PATH, range).await
    }

    /// Hourly passive-reply distribution.
    pub async fn get_interface_summary_hour(&self, range: &DateRange) -> Result<Value> {
        self.post_range(INTERFACE_SUMMARY_HOUR_PATH, range).await
    }
}

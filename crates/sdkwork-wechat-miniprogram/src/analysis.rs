//! Mini program data-analysis APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Error, Query, Result, WechatApp};

const DAILY_RETAIN_PATH: &str = "/datacube/getweanalysisappiddailyretaininfo";
const WEEKLY_RETAIN_PATH: &str = "/datacube/getweanalysisappidweeklyretaininfo";
const MONTHLY_RETAIN_PATH: &str = "/datacube/getweanalysisappidmonthlyretaininfo";
const DAILY_VISIT_TREND_PATH: &str = "/datacube/getweanalysisappiddailyvisittrend";
const WEEKLY_VISIT_TREND_PATH: &str = "/datacube/getweanalysisappidweeklyvisittrend";
const MONTHLY_VISIT_TREND_PATH: &str = "/datacube/getweanalysisappidmonthlyvisittrend";
const DAILY_SUMMARY_TREND_PATH: &str = "/datacube/getweanalysisappiddailysummarytrend";
const VISIT_DISTRIBUTION_PATH: &str = "/datacube/getweanalysisappidvisitdistribution";
const VISIT_PAGE_PATH: &str = "/datacube/getweanalysisappidvisitpage";
const USER_PORTRAIT_PATH: &str = "/datacube/getweanalysisappiduserportrait";
const PERFORMANCE_PATH: &str = "/wxa/business/performance/boot";

/// Inclusive date range in `YYYYMMDD` format.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DateRange {
    /// Start date (`YYYYMMDD`).
    pub begin_date: String,
    /// End date (`YYYYMMDD`).
    pub end_date: String,
}

impl DateRange {
    /// Creates a validated date range.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] when either date is not eight ASCII digits.
    pub fn new(begin_date: impl Into<String>, end_date: impl Into<String>) -> Result<Self> {
        let begin_date = begin_date.into();
        let end_date = end_date.into();
        if begin_date.len() != 8 || !begin_date.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(Error::InvalidInput(
                "begin_date must be YYYYMMDD".to_string(),
            ));
        }
        if end_date.len() != 8 || !end_date.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(Error::InvalidInput("end_date must be YYYYMMDD".to_string()));
        }
        Ok(Self {
            begin_date,
            end_date,
        })
    }
}

/// Generic `{ list: [...] }` data-cube response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DataCubeList<T> {
    /// Time-ordered result entries.
    #[serde(default)]
    pub list: Vec<T>,
}

/// One (key, value) count point used by retention data.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountPoint {
    /// Period index or key.
    #[serde(default)]
    pub key: i64,
    /// Count value.
    #[serde(default)]
    pub value: i64,
}

/// Retention entry for one reference date.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RetainData {
    /// Reference date (`YYYYMMDD`).
    #[serde(default)]
    pub ref_date: String,
    /// New-user retention points.
    #[serde(default)]
    pub visit_uv_new: Vec<CountPoint>,
    /// All-user retention points.
    #[serde(default)]
    pub visit_uv: Vec<CountPoint>,
}

/// Visit-trend entry for one reference date or period.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VisitTrendData {
    /// Reference date or week/month.
    #[serde(default)]
    pub ref_date: String,
    /// Number of sessions.
    #[serde(default)]
    pub session_cnt: Option<f64>,
    /// Page views.
    #[serde(default)]
    pub visit_pv: Option<f64>,
    /// Unique visitors.
    #[serde(default)]
    pub visit_uv: Option<f64>,
    /// New unique visitors.
    #[serde(default)]
    pub visit_uv_new: Option<f64>,
    /// Average stay time per visitor.
    #[serde(default)]
    pub stay_time_uv: Option<f64>,
    /// Average stay time per session.
    #[serde(default)]
    pub stay_time_session: Option<f64>,
    /// Average visit depth.
    #[serde(default)]
    pub visit_depth: Option<f64>,
}

/// Daily summary entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SummaryTrendData {
    /// Reference date.
    #[serde(default)]
    pub ref_date: String,
    /// Total visits.
    #[serde(default)]
    pub visit_total: i64,
    /// Share page views.
    #[serde(default)]
    pub share_pv: i64,
    /// Share unique visitors.
    #[serde(default)]
    pub share_uv: i64,
}

/// Visit-distribution entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VisitDistributionData {
    /// Reference date.
    #[serde(default)]
    pub ref_date: String,
    /// Duration-bucket item list.
    #[serde(default)]
    pub item_list: Vec<Value>,
}

/// Visit-page entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VisitPageData {
    /// Reference date.
    #[serde(default)]
    pub ref_date: String,
    /// Page statistics.
    #[serde(default)]
    pub page_list: Vec<Value>,
}

/// User-portrait entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserPortraitData {
    /// Reference date.
    #[serde(default)]
    pub ref_date: String,
    /// New-user portrait buckets.
    #[serde(default)]
    pub visit_uv_new: Option<Value>,
    /// All-user portrait buckets.
    #[serde(default)]
    pub visit_uv: Option<Value>,
}

/// Mini program data-analysis API.
#[derive(Clone, Debug)]
pub struct AnalysisApi {
    app: WechatApp,
}

impl AnalysisApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Daily retention.
    pub async fn daily_retain(&self, range: &DateRange) -> Result<DataCubeList<RetainData>> {
        self.app
            .api()
            .post(DAILY_RETAIN_PATH, Query::new(), range)
            .await
    }

    /// Weekly retention.
    pub async fn weekly_retain(&self, range: &DateRange) -> Result<DataCubeList<RetainData>> {
        self.app
            .api()
            .post(WEEKLY_RETAIN_PATH, Query::new(), range)
            .await
    }

    /// Monthly retention.
    pub async fn monthly_retain(&self, range: &DateRange) -> Result<DataCubeList<RetainData>> {
        self.app
            .api()
            .post(MONTHLY_RETAIN_PATH, Query::new(), range)
            .await
    }

    /// Daily visit trend.
    pub async fn daily_visit_trend(
        &self,
        range: &DateRange,
    ) -> Result<DataCubeList<VisitTrendData>> {
        self.app
            .api()
            .post(DAILY_VISIT_TREND_PATH, Query::new(), range)
            .await
    }

    /// Weekly visit trend.
    pub async fn weekly_visit_trend(
        &self,
        range: &DateRange,
    ) -> Result<DataCubeList<VisitTrendData>> {
        self.app
            .api()
            .post(WEEKLY_VISIT_TREND_PATH, Query::new(), range)
            .await
    }

    /// Monthly visit trend.
    pub async fn monthly_visit_trend(
        &self,
        range: &DateRange,
    ) -> Result<DataCubeList<VisitTrendData>> {
        self.app
            .api()
            .post(MONTHLY_VISIT_TREND_PATH, Query::new(), range)
            .await
    }

    /// Daily summary trend.
    pub async fn daily_summary_trend(
        &self,
        range: &DateRange,
    ) -> Result<DataCubeList<SummaryTrendData>> {
        self.app
            .api()
            .post(DAILY_SUMMARY_TREND_PATH, Query::new(), range)
            .await
    }

    /// Visit distribution.
    pub async fn visit_distribution(
        &self,
        range: &DateRange,
    ) -> Result<DataCubeList<VisitDistributionData>> {
        self.app
            .api()
            .post(VISIT_DISTRIBUTION_PATH, Query::new(), range)
            .await
    }

    /// Visit-page statistics.
    pub async fn visit_page(&self, range: &DateRange) -> Result<DataCubeList<VisitPageData>> {
        self.app
            .api()
            .post(VISIT_PAGE_PATH, Query::new(), range)
            .await
    }

    /// User portrait.
    pub async fn user_portrait(&self, range: &DateRange) -> Result<DataCubeList<UserPortraitData>> {
        self.app
            .api()
            .post(USER_PORTRAIT_PATH, Query::new(), range)
            .await
    }

    /// Performance data with an explicit request body.
    pub async fn performance_data(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(PERFORMANCE_PATH, Query::new(), body)
            .await
    }
}

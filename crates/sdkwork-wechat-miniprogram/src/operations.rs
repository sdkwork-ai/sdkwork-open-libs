//! Mini program code management, audit, release, and platform operations APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

/// Code template commit path.
pub const COMMIT_PATH: &str = "/wxa/commit";
const GET_PAGE_PATH: &str = "/wxa/get_page";
const GET_TRIAL_QRCODE_PATH: &str = "/wxa/get_qrcode";
/// Audit submission path.
pub const SUBMIT_AUDIT_PATH: &str = "/wxa/submit_audit";
/// Audit status query path.
pub const GET_AUDIT_STATUS_PATH: &str = "/wxa/get_auditstatus";
const GET_LATEST_AUDIT_STATUS_PATH: &str = "/wxa/get_latest_auditstatus";
const UNDO_AUDIT_PATH: &str = "/wxa/undocodeaudit";
/// Code release path.
pub const RELEASE_PATH: &str = "/wxa/release";
/// Version rollback path.
pub const REVERT_RELEASE_PATH: &str = "/wxa/revertcoderelease";
/// Gray release path.
pub const GRAY_RELEASE_PATH: &str = "/wxa/grayrelease";
const GET_GRAY_RELEASE_PLAN_PATH: &str = "/wxa/getgrayreleaseplan";
const REVERT_GRAY_RELEASE_PATH: &str = "/wxa/revertgrayrelease";
const GET_VERSION_INFO_PATH: &str = "/wxa/getversioninfo";
const GET_DEV_INFO_PATH: &str = "/wxa/getwxadevinfo";
const SET_VISIT_STATUS_PATH: &str = "/wxa/change_visitstatus";
const GET_VISIT_STATUS_PATH: &str = "/wxa/getvisitstatus";
/// Server request-domain management path.
pub const MODIFY_DOMAIN_PATH: &str = "/wxa/modify_domain";
/// Privacy declaration path.
pub const PRIVACY_PATH: &str = "/cgi-bin/component/setprivacysetting";

/// Request to commit a code template as a development version.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CommitRequest {
    /// Code template id from the service-provider template library.
    pub template_id: i64,
    /// `ext.json` content (JSON string).
    pub ext_json: String,
    /// Version string, at most 64 characters.
    pub user_version: String,
    /// Version description.
    pub user_desc: String,
    /// Whether to upload asynchronously (`1` for async).
    #[serde(rename = "async", skip_serializing_if = "Option::is_none")]
    pub async_upload: Option<i64>,
}

/// Request to submit code for audit.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SubmitAuditRequest {
    /// Audit items (at most five), including configured categories.
    pub item_list: Vec<Value>,
    /// Feedback text, at most 200 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_info: Option<String>,
    /// Pipe-separated media ids for feedback images.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_stuff: Option<String>,
    /// Version description and feature explanation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_desc: Option<String>,
    /// Preview information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_info: Option<Value>,
    /// UGC security declaration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ugc_declare: Option<Value>,
}

/// Audit submission response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SubmitAuditResponse {
    /// Audit id used to query status.
    #[serde(default)]
    pub auditid: Option<i64>,
}

/// Audit status response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuditStatusResponse {
    /// Audit status code (see official documentation).
    #[serde(default)]
    pub status: i64,
    /// Rejection or delay reason.
    #[serde(default)]
    pub reason: Option<String>,
    /// Pipe-separated screenshot media ids on rejection.
    #[serde(default)]
    pub screenshot: Option<String>,
}

/// Gray release plan.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GrayReleasePlan {
    /// Plan status.
    #[serde(default)]
    pub status: i64,
    /// Creation timestamp.
    #[serde(default)]
    pub create_time: i64,
    /// Gray percentage.
    #[serde(default)]
    pub gray_percentage: i64,
}

/// Gray release plan response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GrayReleasePlanResponse {
    /// Current plan.
    #[serde(default)]
    pub gray_release_plan: Option<GrayReleasePlan>,
}

/// Mini program code and operations API.
#[derive(Clone, Debug)]
pub struct OperationsApi {
    app: WechatApp,
}

impl OperationsApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Commits an uploaded code template as a development version.
    pub async fn commit_code(&self, request: &CommitRequest) -> Result<Value> {
        self.app
            .api()
            .post(COMMIT_PATH, Query::new(), request)
            .await
    }

    /// Commits a code template using an explicit provider body.
    pub async fn commit_code_raw(&self, body: &Value) -> Result<Value> {
        self.app.api().post(COMMIT_PATH, Query::new(), body).await
    }

    /// Lists uploaded code pages.
    pub async fn get_page_list(&self) -> Result<Value> {
        self.app.api().get(GET_PAGE_PATH, Query::new()).await
    }

    /// Downloads the trial-version QR code image.
    pub async fn get_trial_qr_code(&self, page: Option<&str>) -> Result<Vec<u8>> {
        let query = Query::new().push_opt("page", page.map(str::to_string));
        self.app
            .api()
            .get_binary(GET_TRIAL_QRCODE_PATH, query)
            .await
    }

    /// Submits code for audit.
    pub async fn submit_audit(&self, request: &SubmitAuditRequest) -> Result<SubmitAuditResponse> {
        self.app
            .api()
            .post(SUBMIT_AUDIT_PATH, Query::new(), request)
            .await
    }

    /// Submits code for audit using an explicit provider body.
    pub async fn submit_audit_raw(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(SUBMIT_AUDIT_PATH, Query::new(), body)
            .await
    }

    /// Queries one audit order.
    pub async fn get_audit_status(&self, audit_id: i64) -> Result<AuditStatusResponse> {
        let body = serde_json::json!({ "auditid": audit_id });
        self.app
            .api()
            .post(GET_AUDIT_STATUS_PATH, Query::new(), &body)
            .await
    }

    /// Queries one audit order using the raw audit id string.
    pub async fn get_audit_status_raw(&self, audit_id: &str) -> Result<Value> {
        let body = serde_json::json!({ "auditid": audit_id });
        self.app
            .api()
            .post(GET_AUDIT_STATUS_PATH, Query::new(), &body)
            .await
    }

    /// Queries the latest audit order.
    pub async fn get_latest_audit_status(&self) -> Result<Value> {
        self.app
            .api()
            .get(GET_LATEST_AUDIT_STATUS_PATH, Query::new())
            .await
    }

    /// Withdraws the pending audit.
    pub async fn undo_audit(&self) -> Result<Value> {
        self.app.api().get(UNDO_AUDIT_PATH, Query::new()).await
    }

    /// Releases the approved version.
    pub async fn release_code(&self) -> Result<()> {
        self.app
            .api()
            .post_ack(RELEASE_PATH, Query::new(), &serde_json::json!({}))
            .await
    }

    /// Rolls back to the previous online version.
    pub async fn revert_code_release(&self, action: Option<&str>) -> Result<Value> {
        let query = Query::new().push_opt("action", action.map(str::to_string));
        self.app.api().get(REVERT_RELEASE_PATH, query).await
    }

    /// Lists rollback candidates or rolls back to `app_version`.
    pub async fn revert_code_release_to(&self, app_version: Option<&str>) -> Result<Value> {
        let query = match app_version {
            Some(version) => Query::new().push("app_version", version.to_string()),
            None => Query::new().push("action", "get_history_version".to_string()),
        };
        self.app.api().get(REVERT_RELEASE_PATH, query).await
    }

    /// Starts a gray release with an explicit body.
    pub async fn gray_release(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(GRAY_RELEASE_PATH, Query::new(), body)
            .await
    }

    /// Returns the current gray release plan.
    pub async fn get_gray_release_plan(&self) -> Result<GrayReleasePlanResponse> {
        self.app
            .api()
            .get(GET_GRAY_RELEASE_PLAN_PATH, Query::new())
            .await
    }

    /// Cancels the current gray release.
    pub async fn revert_gray_release(&self) -> Result<Value> {
        self.app
            .api()
            .get(REVERT_GRAY_RELEASE_PATH, Query::new())
            .await
    }

    /// Returns version information.
    pub async fn get_version_info(&self) -> Result<Value> {
        let body = serde_json::json!({});
        self.app
            .api()
            .post(GET_VERSION_INFO_PATH, Query::new(), &body)
            .await
    }

    /// Returns domain and developer configuration.
    pub async fn get_dev_info(&self) -> Result<Value> {
        self.app.api().get(GET_DEV_INFO_PATH, Query::new()).await
    }

    /// Changes the mini program service status.
    pub async fn set_visit_status(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(SET_VISIT_STATUS_PATH, Query::new(), body)
            .await
    }

    /// Queries the mini program service status.
    pub async fn get_visit_status(&self) -> Result<Value> {
        self.app
            .api()
            .get(GET_VISIT_STATUS_PATH, Query::new())
            .await
    }

    /// Adds, sets, or deletes the mini-program server request domains.
    pub async fn modify_request_domains(
        &self,
        action: &str,
        request_domains: &[String],
    ) -> Result<()> {
        let body = serde_json::json!({
            "action": action,
            "requestdomain": request_domains,
            "wsrequestdomain": [],
            "uploaddomain": [],
            "downloaddomain": [],
            "udpdomain": [],
            "tcpdomain": [],
        });
        self.app
            .api()
            .post_ack(MODIFY_DOMAIN_PATH, Query::new(), &body)
            .await
    }

    /// Sets the mini-program privacy declaration.
    pub async fn set_privacy_setting(&self, privacy: &Value) -> Result<()> {
        self.app
            .api()
            .post_ack(PRIVACY_PATH, Query::new(), privacy)
            .await
    }
}

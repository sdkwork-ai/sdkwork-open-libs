//! Official account customer-service account and session APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::multipart::MultipartForm;
use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const KF_ADD_PATH: &str = "/customservice/kfaccount/add";
const KF_UPDATE_PATH: &str = "/customservice/kfaccount/update";
const KF_DELETE_PATH: &str = "/customservice/kfaccount/del";
const KF_INVITE_PATH: &str = "/customservice/kfaccount/inviteworker";
const KF_UPLOAD_HEAD_PATH: &str = "/customservice/kfaccount/uploadheadimg";
const KF_LIST_PATH: &str = "/cgi-bin/customservice/getkflist";
const KF_ONLINE_LIST_PATH: &str = "/cgi-bin/customservice/getonlinekflist";
const SESSION_LIST_PATH: &str = "/customservice/kfsession/getsessionlist";
const SESSION_CLOSE_PATH: &str = "/customservice/kfsession/close";
const SESSION_CREATE_PATH: &str = "/customservice/kfsession/create";
const SESSION_GET_PATH: &str = "/customservice/kfsession/getsession";
const SESSION_WAIT_PATH: &str = "/customservice/kfsession/getwaitcase";
const MSG_LIST_PATH: &str = "/customservice/msgrecord/getmsglist";

/// Customer-service account info.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct KfAccountInfo {
    /// Customer-service account id.
    #[serde(default)]
    pub kf_account: String,
    /// Customer-service nickname.
    #[serde(default)]
    pub kf_nick: String,
    /// Avatar URL.
    #[serde(default)]
    pub kf_headimgurl: Option<String>,
    /// Online customer-service id.
    #[serde(default)]
    pub kf_id: Option<String>,
    /// Online status.
    #[serde(default)]
    pub status: Option<i64>,
    /// Accepted session count.
    #[serde(default)]
    pub accepted_case_count: Option<i64>,
}

/// Customer-service account list.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct KfAccountList {
    /// Accounts.
    #[serde(default)]
    pub kf_list: Vec<KfAccountInfo>,
}

/// Online customer-service account list.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct OnlineKfAccountList {
    /// Online accounts.
    #[serde(default)]
    pub kf_online_list: Vec<KfAccountInfo>,
}

/// Official account customer-service API.
#[derive(Clone, Debug)]
pub struct KfApi {
    app: WechatApp,
}

impl KfApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Adds a customer-service account.
    pub async fn add_account(
        &self,
        kf_account: &str,
        nickname: &str,
        password: &str,
    ) -> Result<()> {
        let body = serde_json::json!({
            "kf_account": kf_account,
            "nickname": nickname,
            "password": password,
        });
        self.app
            .api()
            .post_ack(KF_ADD_PATH, Query::new(), &body)
            .await
    }

    /// Updates a customer-service account.
    pub async fn update_account(
        &self,
        kf_account: &str,
        nickname: &str,
        password: &str,
    ) -> Result<()> {
        let body = serde_json::json!({
            "kf_account": kf_account,
            "nickname": nickname,
            "password": password,
        });
        self.app
            .api()
            .post_ack(KF_UPDATE_PATH, Query::new(), &body)
            .await
    }

    /// Deletes a customer-service account.
    pub async fn delete_account(&self, kf_account: &str) -> Result<()> {
        let body = serde_json::json!({ "kf_account": kf_account });
        self.app
            .api()
            .post_ack(KF_DELETE_PATH, Query::new(), &body)
            .await
    }

    /// Invites a WeChat user to bind a customer-service account.
    pub async fn invite_worker(&self, kf_account: &str, wechat_id: &str) -> Result<()> {
        let body = serde_json::json!({
            "kf_account": kf_account,
            "invite_wx": wechat_id,
        });
        self.app
            .api()
            .post_ack(KF_INVITE_PATH, Query::new(), &body)
            .await
    }

    /// Uploads a customer-service avatar image.
    pub async fn upload_head_image(
        &self,
        kf_account: &str,
        filename: &str,
        content_type: &str,
        data: impl Into<Vec<u8>>,
    ) -> Result<Value> {
        let form = MultipartForm::new().file("media", filename, content_type, data);
        self.app
            .api()
            .post_multipart(
                KF_UPLOAD_HEAD_PATH,
                Query::new().push("kf_account", kf_account),
                &form,
            )
            .await
    }

    /// Lists customer-service accounts.
    pub async fn get_kf_list(&self) -> Result<KfAccountList> {
        self.app.api().get(KF_LIST_PATH, Query::new()).await
    }

    /// Lists online customer-service accounts.
    pub async fn get_online_kf_list(&self) -> Result<OnlineKfAccountList> {
        self.app.api().get(KF_ONLINE_LIST_PATH, Query::new()).await
    }

    /// Lists sessions of one customer-service account.
    pub async fn get_session_list(&self, kf_account: &str) -> Result<Value> {
        self.app
            .api()
            .get(
                SESSION_LIST_PATH,
                Query::new().push("kf_account", kf_account),
            )
            .await
    }

    /// Closes a session.
    pub async fn close_session(&self, kf_account: &str, openid: &str) -> Result<()> {
        let body = serde_json::json!({ "kf_account": kf_account, "openid": openid });
        self.app
            .api()
            .post_ack(SESSION_CLOSE_PATH, Query::new(), &body)
            .await
    }

    /// Creates a session.
    pub async fn create_session(&self, kf_account: &str, openid: &str) -> Result<()> {
        let body = serde_json::json!({ "kf_account": kf_account, "openid": openid });
        self.app
            .api()
            .post_ack(SESSION_CREATE_PATH, Query::new(), &body)
            .await
    }

    /// Gets the session state of a user.
    pub async fn get_session(&self, openid: &str) -> Result<Value> {
        self.app
            .api()
            .get(SESSION_GET_PATH, Query::new().push("openid", openid))
            .await
    }

    /// Lists pending sessions.
    pub async fn get_wait_case(&self) -> Result<Value> {
        self.app.api().get(SESSION_WAIT_PATH, Query::new()).await
    }

    /// Reads chat records.
    pub async fn get_msg_list(
        &self,
        start_time: i64,
        end_time: i64,
        msg_id: i64,
        number: u32,
    ) -> Result<Value> {
        let query = Query::new()
            .push("starttime", start_time.to_string())
            .push("endtime", end_time.to_string())
            .push("msgid", msg_id.to_string())
            .push("number", number.to_string());
        self.app.api().get(MSG_LIST_PATH, query).await
    }
}

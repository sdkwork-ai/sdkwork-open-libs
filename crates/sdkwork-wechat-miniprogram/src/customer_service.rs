//! Mini program customer-service message APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const CUSTOM_SEND_PATH: &str = "/cgi-bin/message/custom/send";
const TYPING_PATH: &str = "/cgi-bin/message/custom/business/typing";
const KF_ACCOUNT_ADD_PATH: &str = "/customservice/kfaccount/add";
const KF_ACCOUNT_DEL_PATH: &str = "/customservice/kfaccount/del";
const KF_LIST_PATH: &str = "/cgi-bin/customservice/getkflist";
const KF_ONLINE_LIST_PATH: &str = "/cgi-bin/customservice/getonlinekflist";

/// Basic customer-service account info.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct KfAccountInfo {
    /// Customer-service account (usually an email-like id).
    #[serde(default)]
    pub kf_account: String,
    /// Display nickname.
    #[serde(default)]
    pub kf_nick: Option<String>,
    /// Account nickname in some responses.
    #[serde(default)]
    pub nickname: Option<String>,
    /// Avatar URL.
    #[serde(default)]
    pub kf_headimgurl: Option<String>,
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
    pub kf_online_list: Vec<Value>,
}

/// Mini program customer-service API.
#[derive(Clone, Debug)]
pub struct CustomerServiceApi {
    app: WechatApp,
}

impl CustomerServiceApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Sends a text customer-service message.
    pub async fn send_text(&self, openid: &str, content: &str) -> Result<()> {
        let body = serde_json::json!({
            "touser": openid,
            "msgtype": "text",
            "text": { "content": content },
        });
        self.app
            .api()
            .post_ack(CUSTOM_SEND_PATH, Query::new(), &body)
            .await
    }

    /// Sends an image customer-service message.
    pub async fn send_image(&self, openid: &str, media_id: &str) -> Result<()> {
        let body = serde_json::json!({
            "touser": openid,
            "msgtype": "image",
            "image": { "media_id": media_id },
        });
        self.app
            .api()
            .post_ack(CUSTOM_SEND_PATH, Query::new(), &body)
            .await
    }

    /// Sends a mini program card message.
    pub async fn send_miniprogram_page(
        &self,
        openid: &str,
        title: &str,
        pagepath: &str,
        thumb_media_id: &str,
    ) -> Result<()> {
        let body = serde_json::json!({
            "touser": openid,
            "msgtype": "miniprogrampage",
            "miniprogrampage": {
                "title": title,
                "pagepath": pagepath,
                "thumb_media_id": thumb_media_id,
            },
        });
        self.app
            .api()
            .post_ack(CUSTOM_SEND_PATH, Query::new(), &body)
            .await
    }

    /// Sends a link message.
    pub async fn send_link(
        &self,
        openid: &str,
        title: &str,
        description: &str,
        url: &str,
        thumb_url: &str,
    ) -> Result<()> {
        let body = serde_json::json!({
            "touser": openid,
            "msgtype": "link",
            "link": {
                "title": title,
                "description": description,
                "url": url,
                "thumb_url": thumb_url,
            },
        });
        self.app
            .api()
            .post_ack(CUSTOM_SEND_PATH, Query::new(), &body)
            .await
    }

    /// Sends an arbitrary customer-service message body.
    pub async fn send_raw(&self, body: &Value) -> Result<()> {
        self.app
            .api()
            .post_ack(CUSTOM_SEND_PATH, Query::new(), body)
            .await
    }

    /// Sets the customer-service typing status (`Typing` or `CancelTyping`).
    pub async fn typing(&self, openid: &str, command: &str) -> Result<()> {
        let body = serde_json::json!({ "touser": openid, "command": command });
        self.app
            .api()
            .post_ack(TYPING_PATH, Query::new(), &body)
            .await
    }

    /// Adds a customer-service account.
    pub async fn add_kf_account(
        &self,
        kf_account: &str,
        nickname: &str,
        password: Option<&str>,
    ) -> Result<()> {
        let mut body = serde_json::json!({
            "kf_account": kf_account,
            "nickname": nickname,
        });
        if let Some(password) = password {
            if let Some(object) = body.as_object_mut() {
                object.insert("password".to_string(), Value::String(password.to_string()));
            }
        }
        self.app
            .api()
            .post_ack(KF_ACCOUNT_ADD_PATH, Query::new(), &body)
            .await
    }

    /// Deletes a customer-service account.
    pub async fn delete_kf_account(&self, kf_account: &str) -> Result<()> {
        let body = serde_json::json!({ "kf_account": kf_account });
        self.app
            .api()
            .post_ack(KF_ACCOUNT_DEL_PATH, Query::new(), &body)
            .await
    }

    /// Lists all customer-service accounts.
    pub async fn get_kf_list(&self) -> Result<KfAccountList> {
        self.app.api().get(KF_LIST_PATH, Query::new()).await
    }

    /// Lists online customer-service accounts.
    pub async fn get_online_kf_list(&self) -> Result<OnlineKfAccountList> {
        self.app.api().get(KF_ONLINE_LIST_PATH, Query::new()).await
    }
}

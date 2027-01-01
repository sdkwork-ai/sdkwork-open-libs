//! Official account follower, tag, and blacklist APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const USER_INFO_PATH: &str = "/cgi-bin/user/info";
const BATCH_USER_INFO_PATH: &str = "/cgi-bin/user/info/batchget";
const FOLLOWERS_PATH: &str = "/cgi-bin/user/get";
const UPDATE_REMARK_PATH: &str = "/cgi-bin/user/info/updateremark";
const TAG_CREATE_PATH: &str = "/cgi-bin/tags/create";
const TAG_GET_PATH: &str = "/cgi-bin/tags/get";
const TAG_UPDATE_PATH: &str = "/cgi-bin/tags/update";
const TAG_DELETE_PATH: &str = "/cgi-bin/tags/delete";
const TAG_FOLLOWERS_PATH: &str = "/cgi-bin/user/tag/get";
const BATCH_TAGGING_PATH: &str = "/cgi-bin/tags/members/batchtagging";
const BATCH_UNTAGGING_PATH: &str = "/cgi-bin/tags/members/batchuntagging";
const USER_TAG_LIST_PATH: &str = "/cgi-bin/tags/getidlist";
const BATCH_BLACKLIST_PATH: &str = "/cgi-bin/tags/members/batchblacklist";
const BATCH_UNBLACKLIST_PATH: &str = "/cgi-bin/tags/members/batchunblacklist";
const BLACKLIST_PATH: &str = "/cgi-bin/tags/members/getblacklist";
const CHANGE_OPENID_PATH: &str = "/cgi-bin/changeopenid";

/// Basic follower information.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserInfo {
    /// Whether the user follows the account.
    #[serde(default)]
    pub subscribe: i64,
    /// User openid.
    #[serde(default)]
    pub openid: String,
    /// Nickname.
    #[serde(default)]
    pub nickname: Option<String>,
    /// Sex: 1 male, 2 female, 0 unknown.
    #[serde(default)]
    pub sex: Option<i64>,
    /// Language.
    #[serde(default)]
    pub language: Option<String>,
    /// City.
    #[serde(default)]
    pub city: Option<String>,
    /// Province.
    #[serde(default)]
    pub province: Option<String>,
    /// Country.
    #[serde(default)]
    pub country: Option<String>,
    /// Avatar URL.
    #[serde(default)]
    pub headimgurl: Option<String>,
    /// Subscription timestamp.
    #[serde(default)]
    pub subscribe_time: Option<i64>,
    /// Unionid when bound to an open platform account.
    #[serde(default)]
    pub unionid: Option<String>,
    /// Remark name.
    #[serde(default)]
    pub remark: Option<String>,
    /// Group id.
    #[serde(default)]
    pub groupid: Option<i64>,
    /// Tag ids.
    #[serde(default)]
    pub tagid_list: Vec<i64>,
    /// Subscription scene.
    #[serde(default)]
    pub subscribe_scene: Option<String>,
    /// QR scene id.
    #[serde(default)]
    pub qr_scene: Option<i64>,
    /// QR scene string.
    #[serde(default)]
    pub qr_scene_str: Option<String>,
}

/// One user info query.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserQuery {
    /// User openid.
    pub openid: String,
    /// Language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// Batch user info response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct UserInfoListResponse {
    /// User information entries.
    #[serde(default)]
    pub user_info_list: Vec<UserInfo>,
}

/// Follower openid list page.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct FollowerData {
    /// Openids.
    #[serde(default)]
    pub openid: Vec<String>,
}

/// Follower list response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct FollowersResponse {
    /// Total followers.
    #[serde(default)]
    pub total: i64,
    /// Number returned in this response.
    #[serde(default)]
    pub count: i64,
    /// Openid list.
    #[serde(default)]
    pub data: Option<FollowerData>,
    /// Next page cursor.
    #[serde(default)]
    pub next_openid: Option<String>,
}

/// Follower tag.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tag {
    /// Tag id.
    #[serde(default)]
    pub id: i64,
    /// Tag name.
    #[serde(default)]
    pub name: String,
    /// Follower count (returned by list).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
}

/// Tag list response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TagListResponse {
    /// Tags.
    #[serde(default)]
    pub tags: Vec<Tag>,
}

/// Tag creation response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TagCreateResponse {
    /// Created tag.
    #[serde(default)]
    pub tag: Tag,
}

/// Followers under a tag.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TagFollowersResponse {
    /// Total count.
    #[serde(default)]
    pub count: i64,
    /// Openid list.
    #[serde(default)]
    pub data: Option<FollowerData>,
    /// Next page cursor.
    #[serde(default)]
    pub next_openid: Option<String>,
}

/// Tag id list of one user.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct UserTagIdResponse {
    /// Tag ids.
    #[serde(default)]
    pub tagid_list: Vec<i64>,
}

/// Openid conversion result entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OpenIdConversion {
    /// Original openid.
    #[serde(default)]
    pub ori_openid: String,
    /// Converted openid.
    #[serde(default)]
    pub new_openid: String,
    /// Error message for this entry.
    #[serde(default)]
    pub err_msg: String,
}

/// Openid conversion response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ChangeOpenIdResponse {
    /// Conversion results.
    #[serde(default)]
    pub result_list: Vec<OpenIdConversion>,
}

/// Official account follower/tag API.
#[derive(Clone, Debug)]
pub struct UserApi {
    app: WechatApp,
}

impl UserApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Reads one follower.
    pub async fn get_user_info(&self, openid: &str, lang: Option<&str>) -> Result<UserInfo> {
        let query = Query::new()
            .push("openid", openid.to_string())
            .push_opt("lang", lang.map(str::to_string));
        self.app.api().get(USER_INFO_PATH, query).await
    }

    /// Reads follower information in batch (at most 100).
    pub async fn batch_get_user_info(&self, queries: &[UserQuery]) -> Result<UserInfoListResponse> {
        let body = serde_json::json!({ "user_list": queries });
        self.app
            .api()
            .post(BATCH_USER_INFO_PATH, Query::new(), &body)
            .await
    }

    /// Lists followers.
    pub async fn get_followers(&self, next_openid: Option<&str>) -> Result<FollowersResponse> {
        let query = Query::new().push_opt("next_openid", next_openid.map(str::to_string));
        self.app.api().get(FOLLOWERS_PATH, query).await
    }

    /// Updates a follower remark.
    pub async fn update_remark(&self, openid: &str, remark: &str) -> Result<()> {
        let body = serde_json::json!({ "openid": openid, "remark": remark });
        self.app
            .api()
            .post_ack(UPDATE_REMARK_PATH, Query::new(), &body)
            .await
    }

    /// Creates a tag.
    pub async fn create_tag(&self, name: &str) -> Result<Tag> {
        let body = serde_json::json!({ "tag": { "name": name } });
        let response: TagCreateResponse = self
            .app
            .api()
            .post(TAG_CREATE_PATH, Query::new(), &body)
            .await?;
        Ok(response.tag)
    }

    /// Lists tags.
    pub async fn get_tags(&self) -> Result<Vec<Tag>> {
        let response: TagListResponse = self.app.api().get(TAG_GET_PATH, Query::new()).await?;
        Ok(response.tags)
    }

    /// Renames a tag.
    pub async fn update_tag(&self, tag_id: i64, name: &str) -> Result<()> {
        let body = serde_json::json!({ "tag": { "id": tag_id, "name": name } });
        self.app
            .api()
            .post_ack(TAG_UPDATE_PATH, Query::new(), &body)
            .await
    }

    /// Deletes a tag.
    pub async fn delete_tag(&self, tag_id: i64) -> Result<()> {
        let body = serde_json::json!({ "tag": { "id": tag_id } });
        self.app
            .api()
            .post_ack(TAG_DELETE_PATH, Query::new(), &body)
            .await
    }

    /// Lists followers under a tag.
    pub async fn get_tag_followers(
        &self,
        tag_id: i64,
        next_openid: Option<&str>,
    ) -> Result<TagFollowersResponse> {
        let query = Query::new()
            .push("tagid", tag_id.to_string())
            .push_opt("next_openid", next_openid.map(str::to_string));
        self.app.api().get(TAG_FOLLOWERS_PATH, query).await
    }

    /// Adds a tag to users in batch.
    pub async fn batch_tag(&self, openids: &[String], tag_id: i64) -> Result<()> {
        let body = serde_json::json!({ "openid_list": openids, "tagid": tag_id });
        self.app
            .api()
            .post_ack(BATCH_TAGGING_PATH, Query::new(), &body)
            .await
    }

    /// Removes a tag from users in batch.
    pub async fn batch_untag(&self, openids: &[String], tag_id: i64) -> Result<()> {
        let body = serde_json::json!({ "openid_list": openids, "tagid": tag_id });
        self.app
            .api()
            .post_ack(BATCH_UNTAGGING_PATH, Query::new(), &body)
            .await
    }

    /// Lists tag ids of one user.
    pub async fn get_user_tag_ids(&self, openid: &str) -> Result<Vec<i64>> {
        let body = serde_json::json!({ "openid": openid });
        let response: UserTagIdResponse = self
            .app
            .api()
            .post(USER_TAG_LIST_PATH, Query::new(), &body)
            .await?;
        Ok(response.tagid_list)
    }

    /// Adds users to the blacklist.
    pub async fn batch_blacklist(&self, openids: &[String]) -> Result<()> {
        let body = serde_json::json!({ "openid_list": openids });
        self.app
            .api()
            .post_ack(BATCH_BLACKLIST_PATH, Query::new(), &body)
            .await
    }

    /// Removes users from the blacklist.
    pub async fn batch_unblacklist(&self, openids: &[String]) -> Result<()> {
        let body = serde_json::json!({ "openid_list": openids });
        self.app
            .api()
            .post_ack(BATCH_UNBLACKLIST_PATH, Query::new(), &body)
            .await
    }

    /// Lists blacklisted users.
    pub async fn get_blacklist(&self, begin_openid: Option<&str>) -> Result<Value> {
        let body = serde_json::json!({ "begin_openid": begin_openid.unwrap_or_default() });
        self.app
            .api()
            .post(BLACKLIST_PATH, Query::new(), &body)
            .await
    }

    /// Converts openids between two appids.
    pub async fn change_openid(
        &self,
        from_appid: &str,
        openids: &[String],
    ) -> Result<ChangeOpenIdResponse> {
        let body = serde_json::json!({ "from_appid": from_appid, "openid_list": openids });
        self.app
            .api()
            .post(CHANGE_OPENID_PATH, Query::new(), &body)
            .await
    }
}

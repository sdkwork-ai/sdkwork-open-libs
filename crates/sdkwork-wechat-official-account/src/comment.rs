//! Official account comment (leave-message) management APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const OPEN_PATH: &str = "/cgi-bin/comment/open";
const CLOSE_PATH: &str = "/cgi-bin/comment/close";
const LIST_PATH: &str = "/cgi-bin/comment/list";
const MARK_ELECT_PATH: &str = "/cgi-bin/comment/markelect";
const UNMARK_ELECT_PATH: &str = "/cgi-bin/comment/unmarkelect";
const DELETE_PATH: &str = "/cgi-bin/comment/delete";
const REPLY_ADD_PATH: &str = "/cgi-bin/comment/reply/add";
const REPLY_DELETE_PATH: &str = "/cgi-bin/comment/reply/delete";

/// Comment list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CommentListResponse {
    /// Total comments.
    #[serde(default)]
    pub total: i64,
    /// Comment entries.
    #[serde(default)]
    pub comment: Vec<Value>,
}

/// Official account comment API.
#[derive(Clone, Debug)]
pub struct CommentApi {
    app: WechatApp,
}

impl CommentApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Opens comments for one published article.
    pub async fn open(&self, msg_data_id: i64, index: i64) -> Result<()> {
        let body = serde_json::json!({ "msg_data_id": msg_data_id, "index": index });
        self.app
            .api()
            .post_ack(OPEN_PATH, Query::new(), &body)
            .await
    }

    /// Closes comments for one published article.
    pub async fn close(&self, msg_data_id: i64, index: i64) -> Result<()> {
        let body = serde_json::json!({ "msg_data_id": msg_data_id, "index": index });
        self.app
            .api()
            .post_ack(CLOSE_PATH, Query::new(), &body)
            .await
    }

    /// Lists comments for one published article.
    pub async fn list(
        &self,
        msg_data_id: i64,
        index: i64,
        begin: u32,
        count: u32,
        comment_type: Option<i32>,
    ) -> Result<CommentListResponse> {
        let body = serde_json::json!({
            "msg_data_id": msg_data_id,
            "index": index,
            "begin": begin,
            "count": count,
            "type": comment_type,
        });
        self.app.api().post(LIST_PATH, Query::new(), &body).await
    }

    /// Marks a comment as featured.
    pub async fn mark_elect(
        &self,
        msg_data_id: i64,
        index: i64,
        user_comment_id: i64,
    ) -> Result<()> {
        let body = serde_json::json!({
            "msg_data_id": msg_data_id,
            "index": index,
            "user_comment_id": user_comment_id,
        });
        self.app
            .api()
            .post_ack(MARK_ELECT_PATH, Query::new(), &body)
            .await
    }

    /// Removes the featured mark from a comment.
    pub async fn unmark_elect(
        &self,
        msg_data_id: i64,
        index: i64,
        user_comment_id: i64,
    ) -> Result<()> {
        let body = serde_json::json!({
            "msg_data_id": msg_data_id,
            "index": index,
            "user_comment_id": user_comment_id,
        });
        self.app
            .api()
            .post_ack(UNMARK_ELECT_PATH, Query::new(), &body)
            .await
    }

    /// Deletes a comment.
    pub async fn delete(&self, msg_data_id: i64, index: i64, user_comment_id: i64) -> Result<()> {
        let body = serde_json::json!({
            "msg_data_id": msg_data_id,
            "index": index,
            "user_comment_id": user_comment_id,
        });
        self.app
            .api()
            .post_ack(DELETE_PATH, Query::new(), &body)
            .await
    }

    /// Replies to a comment.
    pub async fn reply_add(
        &self,
        msg_data_id: i64,
        index: i64,
        user_comment_id: i64,
        content: &str,
    ) -> Result<()> {
        let body = serde_json::json!({
            "msg_data_id": msg_data_id,
            "index": index,
            "user_comment_id": user_comment_id,
            "content": content,
        });
        self.app
            .api()
            .post_ack(REPLY_ADD_PATH, Query::new(), &body)
            .await
    }

    /// Deletes a reply.
    pub async fn reply_delete(
        &self,
        msg_data_id: i64,
        index: i64,
        user_comment_id: i64,
        reply_id: i64,
    ) -> Result<()> {
        let body = serde_json::json!({
            "msg_data_id": msg_data_id,
            "index": index,
            "user_comment_id": user_comment_id,
            "reply_id": reply_id,
        });
        self.app
            .api()
            .post_ack(REPLY_DELETE_PATH, Query::new(), &body)
            .await
    }
}

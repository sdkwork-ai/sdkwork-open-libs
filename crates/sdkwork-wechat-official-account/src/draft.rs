//! Official account draft box APIs.

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

use crate::article::Article;
use crate::types::MediaIdResponse;

const ADD_PATH: &str = "/cgi-bin/draft/add";
const GET_PATH: &str = "/cgi-bin/draft/get";
const DELETE_PATH: &str = "/cgi-bin/draft/delete";
const UPDATE_PATH: &str = "/cgi-bin/draft/update";
const COUNT_PATH: &str = "/cgi-bin/draft/count";
const BATCH_GET_PATH: &str = "/cgi-bin/draft/batchget";
const SWITCH_PATH: &str = "/cgi-bin/draft/switch";

/// Draft content wrapper.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DraftContent {
    /// Articles in this draft.
    #[serde(default)]
    pub news_item: Vec<Article>,
}

/// Draft details response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DraftGetResponse {
    /// Articles in the draft.
    #[serde(default)]
    pub news_item: Vec<Article>,
}

/// One item in a draft list.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DraftItem {
    /// Draft media id.
    #[serde(default)]
    pub media_id: String,
    /// Draft content, omitted when `no_content` is set.
    #[serde(default)]
    pub content: Option<DraftContent>,
    /// Last update timestamp.
    #[serde(default)]
    pub update_time: i64,
}

/// Draft list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DraftBatchResponse {
    /// Total number of draft items.
    #[serde(default)]
    pub total_count: i64,
    /// Number of items in this response.
    #[serde(default)]
    pub item_count: i64,
    /// Draft items.
    #[serde(default)]
    pub item: Vec<DraftItem>,
}

#[derive(Deserialize)]
struct CountResponse {
    #[serde(default)]
    total_count: i64,
}

/// Draft box switch state.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DraftSwitchResponse {
    /// 0 closed, 1 open.
    #[serde(default)]
    pub is_open: Option<i64>,
}

/// Official account draft API.
#[derive(Clone, Debug)]
pub struct DraftApi {
    app: WechatApp,
}

impl DraftApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Adds a draft composed of one or more articles.
    pub async fn add(&self, articles: &[Article]) -> Result<MediaIdResponse> {
        let body = serde_json::json!({ "articles": articles });
        self.app.api().post(ADD_PATH, Query::new(), &body).await
    }

    /// Reads a draft.
    pub async fn get(&self, media_id: &str) -> Result<DraftGetResponse> {
        let body = serde_json::json!({ "media_id": media_id });
        self.app.api().post(GET_PATH, Query::new(), &body).await
    }

    /// Deletes a draft.
    pub async fn delete(&self, media_id: &str) -> Result<()> {
        let body = serde_json::json!({ "media_id": media_id });
        self.app
            .api()
            .post_ack(DELETE_PATH, Query::new(), &body)
            .await
    }

    /// Replaces one article inside a draft.
    pub async fn update(&self, media_id: &str, index: u32, article: &Article) -> Result<()> {
        let body = serde_json::json!({
            "media_id": media_id,
            "index": index,
            "articles": article,
        });
        self.app
            .api()
            .post_ack(UPDATE_PATH, Query::new(), &body)
            .await
    }

    /// Returns the total number of drafts.
    pub async fn count(&self) -> Result<i64> {
        let response: CountResponse = self.app.api().get(COUNT_PATH, Query::new()).await?;
        Ok(response.total_count)
    }

    /// Lists drafts (count must be between 1 and 20).
    pub async fn batch_get(
        &self,
        offset: u32,
        count: u32,
        no_content: Option<u8>,
    ) -> Result<DraftBatchResponse> {
        let body = serde_json::json!({
            "offset": offset,
            "count": count,
            "no_content": no_content,
        });
        self.app
            .api()
            .post(BATCH_GET_PATH, Query::new(), &body)
            .await
    }

    /// Opens the draft box, or only checks its state when `checkonly` is true.
    pub async fn switch(&self, checkonly: bool) -> Result<DraftSwitchResponse> {
        let query = Query::new().push_opt("checkonly", checkonly.then_some("1"));
        self.app.api().post_empty(SWITCH_PATH, query).await
    }
}

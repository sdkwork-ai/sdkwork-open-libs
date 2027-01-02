//! Official account publication (freepublish) APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

use crate::article::Article;

const SUBMIT_PATH: &str = "/cgi-bin/freepublish/submit";
const GET_PATH: &str = "/cgi-bin/freepublish/get";
const DELETE_PATH: &str = "/cgi-bin/freepublish/delete";
const GET_ARTICLE_PATH: &str = "/cgi-bin/freepublish/getarticle";
const BATCH_GET_PATH: &str = "/cgi-bin/freepublish/batchget";

/// Response after submitting a draft for publication.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SubmitPublishResponse {
    /// Publication task id.
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_string_or_number"
    )]
    pub publish_id: String,
    /// Message data id.
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_option_string_or_number"
    )]
    pub msg_data_id: Option<String>,
}

/// Publication task status.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PublishStatusResponse {
    /// Publication task id.
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_string_or_number"
    )]
    pub publish_id: String,
    /// 0 success, 1 publishing, 2/3/4 failures, 5/6 removed or blocked.
    #[serde(default)]
    pub publish_status: i64,
    /// Published article id.
    #[serde(default)]
    pub article_id: Option<String>,
    /// Article details.
    #[serde(default)]
    pub article_detail: Option<Value>,
    /// Indices of articles that failed.
    #[serde(default)]
    pub fail_idx: Vec<i64>,
}

/// Published article response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PublishedArticleResponse {
    /// Published articles.
    #[serde(default)]
    pub news_item: Vec<Article>,
}

/// Publication list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PublishBatchResponse {
    /// Total number of publications.
    #[serde(default)]
    pub total_count: i64,
    /// Number of items in this response.
    #[serde(default)]
    pub item_count: i64,
    /// Publication items.
    #[serde(default)]
    pub item: Vec<Value>,
}

/// Official account publication API.
#[derive(Clone, Debug)]
pub struct PublishApi {
    app: WechatApp,
}

impl PublishApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Publishes a draft.
    pub async fn submit(&self, media_id: &str) -> Result<SubmitPublishResponse> {
        let body = serde_json::json!({ "media_id": media_id });
        self.app.api().post(SUBMIT_PATH, Query::new(), &body).await
    }

    /// Queries publication status.
    pub async fn get(&self, publish_id: &str) -> Result<PublishStatusResponse> {
        let body = serde_json::json!({ "publish_id": publish_id });
        self.app.api().post(GET_PATH, Query::new(), &body).await
    }

    /// Deletes a published article.
    pub async fn delete(&self, article_id: &str) -> Result<()> {
        let body = serde_json::json!({ "article_id": article_id });
        self.app
            .api()
            .post_ack(DELETE_PATH, Query::new(), &body)
            .await
    }

    /// Reads a published article.
    pub async fn get_article(&self, article_id: &str) -> Result<PublishedArticleResponse> {
        let body = serde_json::json!({ "article_id": article_id });
        self.app
            .api()
            .post(GET_ARTICLE_PATH, Query::new(), &body)
            .await
    }

    /// Lists published items.
    pub async fn batch_get(
        &self,
        offset: u32,
        count: u32,
        no_content: Option<u8>,
    ) -> Result<PublishBatchResponse> {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_response_accepts_string_and_numeric_identifiers() {
        let text = serde_json::from_str::<SubmitPublishResponse>(
            r#"{"publish_id":"PUBLISH_ID_1","msg_data_id":"MSG_1"}"#,
        );
        assert!(text.is_ok());
        if let Ok(text) = text {
            assert_eq!(text.publish_id, "PUBLISH_ID_1");
            assert_eq!(text.msg_data_id.as_deref(), Some("MSG_1"));
        }

        let numeric = serde_json::from_str::<SubmitPublishResponse>(
            r#"{"publish_id":100000001,"msg_data_id":206227730}"#,
        );
        assert!(numeric.is_ok());
        if let Ok(numeric) = numeric {
            assert_eq!(numeric.publish_id, "100000001");
            assert_eq!(numeric.msg_data_id.as_deref(), Some("206227730"));
        }
    }

    #[test]
    fn submit_response_defaults_missing_identifiers() {
        let missing = serde_json::from_str::<SubmitPublishResponse>("{}");
        assert!(missing.is_ok());
        if let Ok(missing) = missing {
            assert!(missing.publish_id.is_empty());
            assert!(missing.msg_data_id.is_none());
        }
    }
}

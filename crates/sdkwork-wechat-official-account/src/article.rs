//! Shared article model used by drafts, permanent material, and publication responses.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One official account article (图文消息).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Article {
    /// Article type: `news` (default) or `newspic`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_type: Option<String>,
    /// Title, at most 32 characters.
    #[serde(default)]
    pub title: String,
    /// Author, at most 16 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Digest, at most 120 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    /// HTML content (less than 20,000 characters and 1 MiB).
    #[serde(default)]
    pub content: String,
    /// Original article URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_source_url: Option<String>,
    /// Cover image media id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb_media_id: Option<String>,
    /// Whether comments are open (0 or 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_open_comment: Option<u32>,
    /// Whether only followers may comment (0 or 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_fans_can_comment: Option<u32>,
    /// 2.35:1 cover crop coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pic_crop_235_1: Option<String>,
    /// 1:1 cover crop coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pic_crop_1_1: Option<String>,
    /// Image list for `newspic` articles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_info: Option<Value>,
    /// Article URL returned in read responses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Cover image URL returned in read responses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb_url: Option<String>,
}

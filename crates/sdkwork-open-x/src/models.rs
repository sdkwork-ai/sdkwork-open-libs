//! X API v2 request and response models.

use serde::{Deserialize, Serialize};

/// Generic X API v2 response envelope.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct XEnvelope<T> {
    /// Response data.
    #[serde(default)]
    pub data: Option<T>,
    /// Expanded objects.
    #[serde(default)]
    pub includes: Option<serde_json::Value>,
    /// Pagination metadata.
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
    /// Partial errors.
    #[serde(default)]
    pub errors: Option<Vec<serde_json::Value>>,
}

/// X user.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct XUser {
    /// User id.
    #[serde(default)]
    pub id: String,
    /// Display name.
    #[serde(default)]
    pub name: String,
    /// Username without `@`.
    #[serde(default)]
    pub username: String,
    /// Description.
    #[serde(default)]
    pub description: Option<String>,
    /// Profile image URL.
    #[serde(default)]
    pub profile_image_url: Option<String>,
    /// Verified flag.
    #[serde(default)]
    pub verified: Option<bool>,
    /// Public metrics.
    #[serde(default)]
    pub public_metrics: Option<serde_json::Value>,
}

/// X tweet.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct XTweet {
    /// Tweet id.
    #[serde(default)]
    pub id: String,
    /// Tweet text.
    #[serde(default)]
    pub text: String,
    /// Author id.
    #[serde(default)]
    pub author_id: Option<String>,
    /// Creation time.
    #[serde(default)]
    pub created_at: Option<String>,
    /// Conversation id.
    #[serde(default)]
    pub conversation_id: Option<String>,
    /// Edit history ids.
    #[serde(default)]
    pub edit_history_tweet_ids: Vec<String>,
    /// Public metrics.
    #[serde(default)]
    pub public_metrics: Option<serde_json::Value>,
    /// Referenced tweets.
    #[serde(default)]
    pub referenced_tweets: Option<serde_json::Value>,
    /// Language.
    #[serde(default)]
    pub lang: Option<String>,
}

/// Reply target for creating a tweet.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct XReply {
    /// Tweet id being replied to.
    pub in_reply_to_tweet_id: String,
}

/// Media attachment for creating a tweet.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct XMedia {
    /// Media ids.
    pub media_ids: Vec<String>,
    /// Whether media is tagged for multiple photos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tagged_user_ids: Option<Vec<String>>,
}

/// Request to create a tweet.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CreateTweetRequest {
    /// Tweet text.
    pub text: String,
    /// Reply target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<XReply>,
    /// Quoted tweet id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_tweet_id: Option<String>,
    /// Media attachment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<XMedia>,
    /// Poll options (passed through to the API).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<serde_json::Value>,
    /// Reply settings (`everyone`, `mentionedUsers`, `following`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_settings: Option<String>,
}

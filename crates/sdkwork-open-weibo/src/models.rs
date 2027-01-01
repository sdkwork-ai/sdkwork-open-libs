//! Weibo OAuth, user, and status models.

use serde::{Deserialize, Serialize};

/// Weibo OAuth2 token response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeiboOAuthToken {
    /// Access token.
    #[serde(default)]
    pub access_token: String,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: u64,
    /// Refresh hint in seconds.
    #[serde(default)]
    pub remind_in: Option<String>,
    /// User uid.
    #[serde(default)]
    pub uid: Option<String>,
    /// Refresh token when returned.
    #[serde(default)]
    pub refresh_token: Option<String>,
}

/// Weibo user profile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeiboUser {
    /// Numeric user id.
    #[serde(default)]
    pub id: i64,
    /// String user id.
    #[serde(default)]
    pub idstr: String,
    /// Display name.
    #[serde(default)]
    pub screen_name: String,
    /// Nickname.
    #[serde(default)]
    pub name: Option<String>,
    /// Avatar URL.
    #[serde(default)]
    pub profile_image_url: Option<String>,
    /// Description.
    #[serde(default)]
    pub description: Option<String>,
    /// Verified flag.
    #[serde(default)]
    pub verified: Option<bool>,
    /// Followers count.
    #[serde(default)]
    pub followers_count: Option<i64>,
    /// Friends count.
    #[serde(default)]
    pub friends_count: Option<i64>,
    /// Statuses count.
    #[serde(default)]
    pub statuses_count: Option<i64>,
}

/// Weibo status (post).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeiboStatus {
    /// Numeric status id.
    #[serde(default)]
    pub id: i64,
    /// String status id.
    #[serde(default)]
    pub idstr: String,
    /// Status text.
    #[serde(default)]
    pub text: String,
    /// Creation time.
    #[serde(default)]
    pub created_at: Option<String>,
    /// Author.
    #[serde(default)]
    pub user: Option<WeiboUser>,
    /// Repost count.
    #[serde(default)]
    pub reposts_count: Option<i64>,
    /// Comment count.
    #[serde(default)]
    pub comments_count: Option<i64>,
    /// Like count.
    #[serde(default)]
    pub attitudes_count: Option<i64>,
    /// Source client.
    #[serde(default)]
    pub source: Option<String>,
}
/// Weibo comment.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeiboComment {
    /// Numeric comment id.
    #[serde(default)]
    pub id: i64,
    /// String comment id.
    #[serde(default)]
    pub idstr: String,
    /// Comment text.
    #[serde(default)]
    pub text: String,
    /// Creation time.
    #[serde(default)]
    pub created_at: Option<String>,
    /// Author.
    #[serde(default)]
    pub user: Option<WeiboUser>,
    /// Commented status.
    #[serde(default)]
    pub status: Option<WeiboStatus>,
}

/// Comment list response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct WeiboCommentList {
    /// Comments.
    #[serde(default)]
    pub comments: Vec<WeiboComment>,
    /// Total comment count.
    #[serde(default)]
    pub total_number: Option<i64>,
}

/// User list response (friends / followers).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct WeiboUserList {
    /// Users.
    #[serde(default)]
    pub users: Vec<WeiboUser>,
    /// Total number.
    #[serde(default)]
    pub total_number: Option<i64>,
    /// Next cursor.
    #[serde(default)]
    pub next_cursor: Option<i64>,
    /// Previous cursor.
    #[serde(default)]
    pub previous_cursor: Option<i64>,
}

/// Weibo favorite entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeiboFavorite {
    /// Numeric favorite id.
    #[serde(default)]
    pub id: i64,
    /// String favorite id.
    #[serde(default)]
    pub idstr: String,
    /// Favorited status.
    #[serde(default)]
    pub status: Option<WeiboStatus>,
    /// Favorite time.
    #[serde(default)]
    pub favorited_time: Option<String>,
    /// Tags.
    #[serde(default)]
    pub tags: Vec<serde_json::Value>,
}

/// Favorite list response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct WeiboFavoriteList {
    /// Favorites.
    #[serde(default)]
    pub favorites: Vec<WeiboFavorite>,
    /// Total number.
    #[serde(default)]
    pub total_number: Option<i64>,
}

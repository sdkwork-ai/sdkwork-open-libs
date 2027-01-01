//! Small shared response types.

use serde::{Deserialize, Serialize};

/// Response carrying a media id.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaIdResponse {
    /// Media id assigned by WeChat.
    #[serde(default)]
    pub media_id: String,
}

/// Standard acknowledgement with WeChat error fields.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AckResponse {
    /// WeChat error code (zero on success).
    #[serde(default)]
    pub errcode: i64,
    /// WeChat error message.
    #[serde(default)]
    pub errmsg: String,
}

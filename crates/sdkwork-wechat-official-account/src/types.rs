//! Small shared response types.

use serde::{Deserialize, Serialize};
use serde_json::Value;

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

/// Deserializes a WeChat identifier that may arrive as a JSON string or number.
pub(crate) fn deserialize_string_or_number<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        Some(Value::String(text)) => Ok(text),
        Some(Value::Number(number)) => Ok(number.to_string()),
        Some(Value::Null) | None => Ok(String::new()),
        _ => Err(serde::de::Error::custom("expected a string or number")),
    }
}

/// Deserializes an optional WeChat identifier that may arrive as a JSON string or number.
pub(crate) fn deserialize_option_string_or_number<'de, D>(
    deserializer: D,
) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        Some(Value::String(text)) => Ok(Some(text)),
        Some(Value::Number(number)) => Ok(Some(number.to_string())),
        Some(Value::Null) | None => Ok(None),
        _ => Err(serde::de::Error::custom("expected a string or number")),
    }
}

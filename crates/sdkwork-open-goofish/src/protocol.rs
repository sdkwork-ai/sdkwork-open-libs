//! Goofish (Xianyu) LWP WebSocket frame construction and identifier helpers.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

/// Errors returned when constructing Goofish protocol frames.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoofishProtocolError {
    /// The cookie did not contain a seller `unb`/`munb` user id.
    MissingSellerId,
    /// A required frame input was missing.
    MissingInput(&'static str),
    /// A JSON payload could not be encoded.
    Serialization(String),
}

impl fmt::Display for GoofishProtocolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSellerId => {
                write!(formatter, "goofish cookie must include unb or munb field")
            }
            Self::MissingInput(message) => write!(formatter, "{message}"),
            Self::Serialization(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for GoofishProtocolError {}

/// Strips the `@goofish` suffix from an IM identifier.
#[must_use]
pub fn strip_goofish_suffix(value: &str) -> String {
    value.split('@').next().unwrap_or(value).to_owned()
}

/// Extracts the seller user id from a Goofish cookie (`unb` or `munb`).
///
/// # Errors
///
/// Returns [`GoofishProtocolError::MissingSellerId`] when neither field carries a value.
pub fn extract_seller_user_id_from_cookie(cookie: &str) -> Result<String, GoofishProtocolError> {
    for part in cookie.split(';') {
        let part = part.trim();
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key == "unb" || key == "munb" {
            let user_id = value.trim();
            if !user_id.is_empty() {
                return Ok(user_id.to_owned());
            }
        }
    }
    Err(GoofishProtocolError::MissingSellerId)
}

/// Generates a Goofish LWP message id (`mid`).
#[must_use]
pub fn generate_mid() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let random_part = timestamp % 1000;
    format!("{random_part}{timestamp} 0")
}

/// Generates a Goofish outbound message UUID.
#[must_use]
pub fn generate_message_uuid() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    format!("-{timestamp}1")
}

/// Builds a Goofish LWP text send frame and returns `(frame_json, mid)`.
///
/// # Errors
///
/// Returns [`GoofishProtocolError::MissingInput`] when a required identifier or the body is
/// empty, or [`GoofishProtocolError::Serialization`] when the frame cannot be encoded.
pub fn build_text_send_frame(
    chat_id: &str,
    recipient_user_id: &str,
    seller_user_id: &str,
    content: &str,
) -> Result<(String, String), GoofishProtocolError> {
    let chat_id = strip_goofish_suffix(chat_id);
    let recipient_user_id = strip_goofish_suffix(recipient_user_id);
    let seller_user_id = strip_goofish_suffix(seller_user_id);

    if chat_id.is_empty() || recipient_user_id.is_empty() || seller_user_id.is_empty() {
        return Err(GoofishProtocolError::MissingInput(
            "chatId, recipientUserId, and sellerUserId are required",
        ));
    }
    if content.trim().is_empty() {
        return Err(GoofishProtocolError::MissingInput(
            "message body must not be empty",
        ));
    }

    let msg_content = json!({
        "contentType": 1,
        "text": { "text": content }
    });
    let content_json = serde_json::to_string(&msg_content)
        .map_err(|error| GoofishProtocolError::Serialization(error.to_string()))?;
    let content_base64 = STANDARD.encode(content_json.as_bytes());
    let mid = generate_mid();

    let frame = json!({
        "lwp": "/r/MessageSend/sendByReceiverScope",
        "headers": { "mid": mid.clone() },
        "body": [
            {
                "uuid": generate_message_uuid(),
                "cid": format!("{chat_id}@goofish"),
                "conversationType": 1,
                "content": {
                    "contentType": 101,
                    "custom": { "type": 1, "data": content_base64 }
                },
                "redPointPolicy": 0,
                "extension": { "extJson": "{}" },
                "ctx": { "appVersion": "1.0", "platform": "web" },
                "mtags": {},
                "msgReadStatusSetting": 1
            },
            {
                "actualReceivers": [
                    format!("{recipient_user_id}@goofish"),
                    format!("{seller_user_id}@goofish")
                ]
            }
        ]
    });

    Ok((
        serde_json::to_string(&frame)
            .map_err(|error| GoofishProtocolError::Serialization(error.to_string()))?,
        mid,
    ))
}

/// Builds the ACK frame required by the Goofish websocket server.
#[must_use]
pub fn build_ack_frame(incoming: &Value) -> Option<String> {
    let headers = incoming.get("headers")?;
    let mut ack_headers = json!({
        "mid": headers.get("mid").and_then(Value::as_str).unwrap_or(""),
        "sid": headers.get("sid").and_then(Value::as_str).unwrap_or(""),
    });
    if ack_headers["mid"].as_str().unwrap_or("").is_empty() {
        ack_headers["mid"] = json!(generate_mid());
    }
    for key in ["app-key", "ua", "dt"] {
        if let Some(value) = headers.get(key) {
            ack_headers[key] = value.clone();
        }
    }
    serde_json::to_string(&json!({ "code": 200, "headers": ack_headers })).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_seller_from_cookie() {
        let user_id = extract_seller_user_id_from_cookie("unb=12345; other=1");
        assert!(user_id.is_ok());
        if let Ok(user_id) = user_id {
            assert_eq!(user_id, "12345");
        }
        assert!(matches!(
            extract_seller_user_id_from_cookie("other=1"),
            Err(GoofishProtocolError::MissingSellerId)
        ));
    }

    #[test]
    fn builds_send_frame_with_mid() {
        let built = build_text_send_frame("chat-1", "buyer-2", "seller-3", "hello");
        assert!(built.is_ok());
        if let Ok((frame, mid)) = built {
            assert!(!mid.is_empty());
            assert!(frame.contains("/r/MessageSend/sendByReceiverScope"));
            assert!(frame.contains("chat-1@goofish"));
            assert!(frame.contains("buyer-2@goofish"));
        }
    }

    #[test]
    fn builds_ack_frame_echoing_transport_headers() {
        let incoming = json!({"headers": {"mid": "m-1", "sid": "s-1", "ua": "ua-1"}});
        let ack = build_ack_frame(&incoming);
        assert!(ack.is_some());
        if let Some(ack) = ack {
            assert!(ack.contains("\"code\":200"));
            assert!(ack.contains("\"mid\":\"m-1\""));
            assert!(ack.contains("\"ua\":\"ua-1\""));
        }
    }
}

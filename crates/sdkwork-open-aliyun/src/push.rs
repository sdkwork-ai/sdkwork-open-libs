//! Alibaba Cloud Mobile Push (EMAS) RPC client.

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open_core::{Error, HttpTransport, Result};
use sdkwork_open_push::{PushDeliveryResult, PushPlatform, PushProvider, PushSendRequest};
use serde_json::Value;

use crate::{AliyunCredentials, AliyunRpcClient};

/// Stable provider code for Alibaba Cloud Mobile Push.
pub const ALIYUN_PUSH_PROVIDER_CODE: &str = "aliyun_push";
/// Alibaba Cloud Mobile Push RPC endpoint.
pub const ALIYUN_PUSH_ENDPOINT: &str = "https://cloudpush.aliyuncs.com";
const ALIYUN_PUSH_VERSION: &str = "2016-08-01";

/// Alibaba Cloud Mobile Push client.
pub struct AliyunPushClient {
    app_key: String,
    client: AliyunRpcClient,
}

impl fmt::Debug for AliyunPushClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AliyunPushClient")
            .field("app_key", &self.app_key)
            .field("client", &self.client)
            .finish()
    }
}

impl AliyunPushClient {
    /// Creates an Aliyun Push client for one app key.
    #[must_use]
    pub fn new(
        app_key: impl Into<String>,
        credentials: AliyunCredentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            app_key: app_key.into(),
            client: AliyunRpcClient::new(
                ALIYUN_PUSH_ENDPOINT,
                ALIYUN_PUSH_VERSION,
                credentials,
                transport,
            ),
        }
    }

    /// Overrides the RPC endpoint (sovereign cloud or test endpoint).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.client = AliyunRpcClient::new(
            endpoint,
            ALIYUN_PUSH_VERSION,
            self.client.credentials.clone(),
            self.client.transport.clone(),
        );
        self
    }

    fn target(token: &str) -> (&'static str, &str) {
        let trimmed = token.trim();
        for (prefix, kind) in [
            ("device:", "DEVICE"),
            ("account:", "ACCOUNT"),
            ("alias:", "ALIAS"),
            ("tag:", "TAG"),
            ("all", "ALL"),
        ] {
            if let Some(rest) = trimmed.strip_prefix(prefix) {
                return (kind, rest);
            }
        }
        ("DEVICE", trimmed)
    }

    fn device_type(platform: PushPlatform) -> &'static str {
        match platform {
            PushPlatform::Ios | PushPlatform::Ipados | PushPlatform::Macos => "2",
            _ => "1",
        }
    }
}

#[async_trait]
impl PushProvider for AliyunPushClient {
    fn provider_code(&self) -> &'static str {
        ALIYUN_PUSH_PROVIDER_CODE
    }

    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult> {
        let (target_kind, target_value) = Self::target(&request.target.token);
        if target_kind != "ALL" && target_value.trim().is_empty() {
            return Ok(PushDeliveryResult::rejected(
                "InvalidTarget",
                "Aliyun Push target value is required",
                false,
                true,
            ));
        }
        let notification = &request.notification;
        let push_type = if notification.silent && !notification.is_visible() {
            "MESSAGE"
        } else {
            "NOTICE"
        };
        let mut params = vec![
            ("AppKey".to_string(), self.app_key.clone()),
            ("Target".to_string(), target_kind.to_string()),
            (
                "DeviceType".to_string(),
                Self::device_type(request.target.platform).to_string(),
            ),
            ("PushType".to_string(), push_type.to_string()),
            ("StoreOffline".to_string(), "true".to_string()),
        ];
        if target_kind != "ALL" {
            params.push(("TargetValue".to_string(), target_value.to_string()));
        }
        if let Some(title) = &notification.title {
            params.push(("Title".to_string(), title.clone()));
        }
        if let Some(body) = &notification.body {
            params.push(("Body".to_string(), body.clone()));
        }
        if !notification.data.is_empty() {
            params.push((
                "ExtParameters".to_string(),
                serde_json::to_string(&notification.data)?,
            ));
        }
        if let Some(ttl) = notification.ttl_seconds {
            params.push(("ExpireTime".to_string(), ttl.to_string()));
        }
        if let Some(category) = &notification.category {
            params.push(("AndroidNotificationChannel".to_string(), category.clone()));
        }
        let result = self.client.call("Push", &params).await;
        match result {
            Ok(value) => Ok(PushDeliveryResult::accepted(
                value
                    .get("MessageId")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            )),
            Err(Error::Provider {
                code,
                message,
                status,
            }) => {
                let lower_code = code.to_ascii_lowercase();
                let lower_message = message.to_ascii_lowercase();
                let token_invalid = lower_code.contains("invalidtarget")
                    || lower_code.contains("targetnotfound")
                    || lower_message.contains("invalid target");
                let retryable = matches!(status, Some(429 | 500 | 502 | 503 | 504));
                Ok(PushDeliveryResult::rejected(
                    code.chars().take(64).collect::<String>(),
                    message.chars().take(300).collect::<String>(),
                    retryable,
                    token_invalid,
                ))
            }
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;
    use sdkwork_open_core::test_support::MockTransport;
    use sdkwork_open_push::{PushDeviceType, PushNotification, PushTarget};
    use serde_json::json;

    #[tokio::test]
    async fn sends_aliyun_push_rpc_request() {
        let transport = Arc::new(MockTransport::new());
        transport
            .push_json(&json!({"MessageId": "ali-1", "RequestId": "req-1"}))
            .expect("response");
        let client = AliyunPushClient::new(
            "app-key",
            AliyunCredentials::new("ak", "secret"),
            transport.clone(),
        );
        let request = PushSendRequest {
            target: PushTarget {
                token: "device:dev-1".to_string(),
                platform: PushPlatform::Android,
                device_type: PushDeviceType::Phone,
            },
            notification: PushNotification {
                title: Some("Hello".to_string()),
                body: Some("World".to_string()),
                ..PushNotification::default()
            },
        };
        let result = client.send(&request).await.expect("send");
        assert!(result.accepted);
        assert_eq!(result.provider_message_id.as_deref(), Some("ali-1"));
        let sent = transport.last_request().expect("request");
        assert!(sent.url.starts_with(ALIYUN_PUSH_ENDPOINT));
        assert!(sent.url.contains("Action=Push"));
        assert!(sent.url.contains("Target=DEVICE"));
        assert!(sent.url.contains("TargetValue=dev-1"));
        assert!(sent.url.contains("Signature="));
    }
}

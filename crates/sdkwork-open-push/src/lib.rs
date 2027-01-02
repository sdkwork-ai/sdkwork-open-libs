//! Provider-neutral cloud push contracts and the built-in provider registry.
//!
//! Platform crates (APNs, FCM, HMS, Honor, Xiaomi, OPPO, vivo, Meizu, Web Push,
//! WNS, Amazon SNS, Aliyun Push) implement [`PushProvider`] and read their
//! metadata from this registry. Consumers keep domain policy and persistence in
//! their own modules; they never carry provider endpoints, signing, or wire
//! formats.

#![warn(missing_docs)]

use std::collections::BTreeMap;

use async_trait::async_trait;
use sdkwork_open_core::Result;
use serde::{Deserialize, Serialize};

/// Device platform family served by a push provider.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PushPlatform {
    /// Apple iOS (iPhone).
    Ios,
    /// Apple iPadOS.
    Ipados,
    /// Apple macOS.
    Macos,
    /// Android.
    Android,
    /// OpenHarmony / HarmonyOS.
    HarmonyOs,
    /// Microsoft Windows.
    Windows,
    /// Standards-based web push.
    Web,
    /// Any other platform capable of receiving provider payloads.
    Other,
}

impl PushPlatform {
    /// Returns the canonical lowercase wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ios => "ios",
            Self::Ipados => "ipados",
            Self::Macos => "macos",
            Self::Android => "android",
            Self::HarmonyOs => "harmonyos",
            Self::Windows => "windows",
            Self::Web => "web",
            Self::Other => "other",
        }
    }

    /// Parses a canonical platform name.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "ios" => Some(Self::Ios),
            "ipados" => Some(Self::Ipados),
            "macos" | "osx" => Some(Self::Macos),
            "android" => Some(Self::Android),
            "harmonyos" | "harmony_os" | "ohos" => Some(Self::HarmonyOs),
            "windows" => Some(Self::Windows),
            "web" | "web_push" | "webpush" | "browser" => Some(Self::Web),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

/// Physical device class targeted by a push message.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PushDeviceType {
    /// Mobile phone.
    Phone,
    /// Tablet.
    Tablet,
    /// Desktop workstation.
    Desktop,
    /// Laptop computer.
    Laptop,
    /// Smart watch.
    Watch,
    /// Television or TV box.
    Tv,
    /// Vehicle head unit.
    Car,
    /// IoT / embedded device.
    Iot,
    /// Browser or progressive web app.
    Web,
    /// Any other device class.
    Other,
}

impl PushDeviceType {
    /// Returns the canonical lowercase wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Phone => "phone",
            Self::Tablet => "tablet",
            Self::Desktop => "desktop",
            Self::Laptop => "laptop",
            Self::Watch => "watch",
            Self::Tv => "tv",
            Self::Car => "car",
            Self::Iot => "iot",
            Self::Web => "web",
            Self::Other => "other",
        }
    }

    /// Parses a canonical device type name.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "phone" | "mobile" => Some(Self::Phone),
            "tablet" | "pad" => Some(Self::Tablet),
            "desktop" => Some(Self::Desktop),
            "laptop" | "notebook" => Some(Self::Laptop),
            "watch" => Some(Self::Watch),
            "tv" | "television" => Some(Self::Tv),
            "car" | "vehicle" => Some(Self::Car),
            "iot" | "embedded" => Some(Self::Iot),
            "web" | "browser" => Some(Self::Web),
            "other" | "unknown" => Some(Self::Other),
            _ => None,
        }
    }
}

/// Delivery priority normalized across providers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PushPriority {
    /// Low priority, battery-friendly delivery.
    Low,
    /// Normal priority (provider default).
    #[default]
    Normal,
    /// High priority.
    High,
    /// Urgent priority, may bypass provider throttles where allowed.
    Urgent,
}

/// Normalized notification payload sent to one device token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushNotification {
    /// Notification title.
    pub title: Option<String>,
    /// Notification body text.
    pub body: Option<String>,
    /// Optional subtitle (APNs / WNS).
    pub subtitle: Option<String>,
    /// Sound name; `None` keeps the device default.
    pub sound: Option<String>,
    /// Badge count to set, where the provider supports it.
    pub badge: Option<i32>,
    /// Image URL for rich notifications.
    pub image_url: Option<String>,
    /// Click action / deep link / web URL.
    pub click_action: Option<String>,
    /// Notification category or Android channel identifier.
    pub category: Option<String>,
    /// Thread identifier used by Apple to group notifications.
    pub thread_id: Option<String>,
    /// Custom string key-value data delivered to the app.
    pub data: BTreeMap<String, String>,
    /// Deliver as a silent/data-only push when the provider supports it.
    pub silent: bool,
    /// Normalized delivery priority.
    pub priority: PushPriority,
    /// Relative time-to-live in seconds. `None` uses the provider default.
    pub ttl_seconds: Option<u32>,
    /// Collapse identifier for replacing queued notifications.
    pub collapse_key: Option<String>,
    /// Scheduled delivery time as Unix epoch seconds.
    pub scheduled_at_unix: Option<i64>,
}

impl PushNotification {
    /// Returns whether the notification carries any user-visible content.
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.title.is_some() || self.body.is_some() || self.subtitle.is_some()
    }
}

/// One device destination addressed by an opaque provider token or handle.
///
/// For Web Push, `token` is the JSON serialization of a browser
/// `PushSubscription` (`endpoint`, `keys.p256dh`, `keys.auth`). For Amazon SNS,
/// `token` is the platform endpoint ARN. For Aliyun Push, `token` is the device
/// id, alias, account, or tag selected by the caller.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PushTarget {
    /// Opaque provider token or destination handle.
    pub token: String,
    /// Device platform.
    pub platform: PushPlatform,
    /// Device class.
    pub device_type: PushDeviceType,
}

/// A single provider-neutral delivery request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushSendRequest {
    /// Device destination.
    pub target: PushTarget,
    /// Notification payload.
    pub notification: PushNotification,
}

/// Normalized provider delivery outcome.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PushDeliveryResult {
    /// Whether the provider accepted the message for delivery.
    pub accepted: bool,
    /// Provider-assigned message id when returned.
    pub provider_message_id: Option<String>,
    /// Whether retrying the same request later may succeed.
    pub retryable: bool,
    /// Whether the destination token is invalid and must be removed.
    pub token_invalid: bool,
    /// Bounded provider error code.
    pub error_code: Option<String>,
    /// Bounded, safe provider error description.
    pub error_message: Option<String>,
}

impl PushDeliveryResult {
    /// Builds an accepted delivery result.
    #[must_use]
    pub fn accepted(provider_message_id: Option<String>) -> Self {
        Self {
            accepted: true,
            provider_message_id,
            ..Self::default()
        }
    }

    /// Builds a rejected delivery result.
    #[must_use]
    pub fn rejected(
        error_code: impl Into<String>,
        error_message: impl Into<String>,
        retryable: bool,
        token_invalid: bool,
    ) -> Self {
        Self {
            accepted: false,
            provider_message_id: None,
            retryable,
            token_invalid,
            error_code: Some(error_code.into()),
            error_message: Some(error_message.into()),
        }
    }
}

/// A provider adapter that delivers one normalized request.
#[async_trait]
pub trait PushProvider: Send + Sync {
    /// Returns the stable provider code from [`provider_registry`].
    fn provider_code(&self) -> &'static str;

    /// Sends one message to one device and normalizes the outcome.
    ///
    /// # Errors
    ///
    /// Returns a typed open-libs error for transport, authentication, or
    /// configuration failures. Provider business rejections that carry a
    /// response are returned as [`PushDeliveryResult`] values instead.
    async fn send(&self, request: &PushSendRequest) -> Result<PushDeliveryResult>;
}

/// Descriptor of one configuration or secret field accepted by a provider.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PushCredentialField {
    /// Field key in the provider config or secret JSON object.
    pub key: &'static str,
    /// Whether the field is required.
    pub required: bool,
    /// Whether the value is secret material (never returned after creation).
    pub secret: bool,
    /// Short operator-facing description.
    pub description: &'static str,
}

/// Built-in metadata for one push provider.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PushProviderDescriptor {
    /// Stable provider code used by credentials, endpoints, and APIs.
    pub code: &'static str,
    /// Human-readable provider name.
    pub display_name: &'static str,
    /// Wire protocol family implemented by the adapter.
    pub protocol_family: &'static str,
    /// Default origin for the provider send endpoint (production).
    pub api_origin: &'static str,
    /// Platforms supported by the provider.
    pub platforms: &'static [PushPlatform],
    /// Device classes supported by the provider.
    pub device_types: &'static [PushDeviceType],
    /// Whether the provider accepts batch tokens natively.
    pub supports_batch: bool,
    /// Whether the provider supports topic subscriptions.
    pub supports_topics: bool,
    /// Whether the provider supports scheduled delivery.
    pub supports_scheduled: bool,
    /// Whether the provider produces delivery receipts.
    pub supports_receipts: bool,
    /// Secret/config fields accepted by the adapter.
    pub credential_fields: &'static [PushCredentialField],
}

const ALL_PLATFORMS: &[PushPlatform] = &[
    PushPlatform::Ios,
    PushPlatform::Ipados,
    PushPlatform::Macos,
    PushPlatform::Android,
    PushPlatform::HarmonyOs,
    PushPlatform::Windows,
    PushPlatform::Web,
];

const ALL_DEVICES: &[PushDeviceType] = &[
    PushDeviceType::Phone,
    PushDeviceType::Tablet,
    PushDeviceType::Desktop,
    PushDeviceType::Laptop,
    PushDeviceType::Watch,
    PushDeviceType::Tv,
    PushDeviceType::Car,
    PushDeviceType::Iot,
    PushDeviceType::Web,
    PushDeviceType::Other,
];

const APPLE_PLATFORMS: &[PushPlatform] =
    &[PushPlatform::Ios, PushPlatform::Ipados, PushPlatform::Macos];
const APPLE_DEVICES: &[PushDeviceType] = &[
    PushDeviceType::Phone,
    PushDeviceType::Tablet,
    PushDeviceType::Desktop,
    PushDeviceType::Laptop,
    PushDeviceType::Watch,
    PushDeviceType::Tv,
    PushDeviceType::Car,
];
const ANDROID_DEVICES: &[PushDeviceType] = &[
    PushDeviceType::Phone,
    PushDeviceType::Tablet,
    PushDeviceType::Watch,
    PushDeviceType::Tv,
    PushDeviceType::Car,
    PushDeviceType::Iot,
    PushDeviceType::Other,
];
const WEB_PLATFORMS: &[PushPlatform] = &[PushPlatform::Web, PushPlatform::Other];
const WEB_DEVICES: &[PushDeviceType] = &[
    PushDeviceType::Web,
    PushDeviceType::Desktop,
    PushDeviceType::Laptop,
    PushDeviceType::Phone,
    PushDeviceType::Tablet,
    PushDeviceType::Other,
];

const APNS_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "teamId",
        required: true,
        secret: false,
        description: "Apple Developer team identifier",
    },
    PushCredentialField {
        key: "keyId",
        required: true,
        secret: false,
        description: "APNs authentication key identifier",
    },
    PushCredentialField {
        key: "topic",
        required: true,
        secret: false,
        description: "Bundle identifier used as apns-topic",
    },
    PushCredentialField {
        key: "sandbox",
        required: false,
        secret: false,
        description: "Use the sandbox APNs host when true",
    },
    PushCredentialField {
        key: "privateKey",
        required: true,
        secret: true,
        description: "PKCS#8 EC P-256 private key (.p8) content",
    },
];

const FCM_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "projectId",
        required: true,
        secret: false,
        description: "Firebase / GCP project id",
    },
    PushCredentialField {
        key: "serviceAccountJson",
        required: true,
        secret: true,
        description: "Firebase service-account JSON document",
    },
];

const HMS_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "appId",
        required: true,
        secret: false,
        description: "Huawei Push Kit application (client) id",
    },
    PushCredentialField {
        key: "clientId",
        required: true,
        secret: true,
        description: "OAuth 2.0 client id",
    },
    PushCredentialField {
        key: "clientSecret",
        required: true,
        secret: true,
        description: "OAuth 2.0 client secret",
    },
];

const HONOR_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "appId",
        required: true,
        secret: false,
        description: "Honor Push application id",
    },
    PushCredentialField {
        key: "clientId",
        required: true,
        secret: true,
        description: "Honor OAuth client id",
    },
    PushCredentialField {
        key: "clientSecret",
        required: true,
        secret: true,
        description: "Honor OAuth client secret",
    },
];

const XIAOMI_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "appSecret",
        required: true,
        secret: true,
        description: "MiPush application secret",
    },
    PushCredentialField {
        key: "packageName",
        required: false,
        secret: false,
        description: "Restricted Android package name",
    },
];

const OPPO_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "appKey",
        required: true,
        secret: false,
        description: "OPPO Push application key",
    },
    PushCredentialField {
        key: "masterSecret",
        required: true,
        secret: true,
        description: "OPPO Push master secret",
    },
    PushCredentialField {
        key: "channelId",
        required: false,
        secret: false,
        description: "Default Android notification channel id",
    },
];

const VIVO_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "appId",
        required: true,
        secret: false,
        description: "vivo Push application id",
    },
    PushCredentialField {
        key: "appKey",
        required: true,
        secret: false,
        description: "vivo Push application key",
    },
    PushCredentialField {
        key: "appSecret",
        required: true,
        secret: true,
        description: "vivo Push application secret",
    },
];

const MEIZU_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "appId",
        required: true,
        secret: false,
        description: "Meizu Push application id",
    },
    PushCredentialField {
        key: "appSecret",
        required: true,
        secret: true,
        description: "Meizu Push application secret",
    },
];

const WEB_PUSH_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "subject",
        required: true,
        secret: false,
        description: "VAPID contact subject (mailto: or https:// URL)",
    },
    PushCredentialField {
        key: "publicKey",
        required: true,
        secret: false,
        description: "VAPID public key (base64url, uncompressed P-256 point)",
    },
    PushCredentialField {
        key: "privateKey",
        required: true,
        secret: true,
        description: "VAPID private key (base64url, 32-byte P-256 scalar)",
    },
];

const WNS_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "packageSid",
        required: true,
        secret: true,
        description: "Windows Store package SID (client id)",
    },
    PushCredentialField {
        key: "clientSecret",
        required: true,
        secret: true,
        description: "Windows Store client secret",
    },
];

const SNS_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "region",
        required: true,
        secret: false,
        description: "AWS region of the SNS platform application",
    },
    PushCredentialField {
        key: "accessKeyId",
        required: true,
        secret: true,
        description: "AWS access key id",
    },
    PushCredentialField {
        key: "secretAccessKey",
        required: true,
        secret: true,
        description: "AWS secret access key",
    },
    PushCredentialField {
        key: "sessionToken",
        required: false,
        secret: true,
        description: "Optional AWS STS session token",
    },
];

const ALIYUN_FIELDS: &[PushCredentialField] = &[
    PushCredentialField {
        key: "appKey",
        required: true,
        secret: false,
        description: "Aliyun Push application key",
    },
    PushCredentialField {
        key: "accessKeyId",
        required: true,
        secret: true,
        description: "Alibaba Cloud access key id",
    },
    PushCredentialField {
        key: "accessKeySecret",
        required: true,
        secret: true,
        description: "Alibaba Cloud access key secret",
    },
    PushCredentialField {
        key: "securityToken",
        required: false,
        secret: true,
        description: "Optional STS security token",
    },
];

const PROVIDERS: &[PushProviderDescriptor] = &[
    PushProviderDescriptor {
        code: "apns",
        display_name: "Apple Push Notification service (APNs)",
        protocol_family: "apple-apns-http2",
        api_origin: "https://api.push.apple.com",
        platforms: APPLE_PLATFORMS,
        device_types: APPLE_DEVICES,
        supports_batch: false,
        supports_topics: false,
        supports_scheduled: false,
        supports_receipts: true,
        credential_fields: APNS_FIELDS,
    },
    PushProviderDescriptor {
        code: "fcm",
        display_name: "Firebase Cloud Messaging (FCM HTTP v1)",
        protocol_family: "google-fcm-http-v1",
        api_origin: "https://fcm.googleapis.com",
        platforms: ALL_PLATFORMS,
        device_types: ALL_DEVICES,
        supports_batch: false,
        supports_topics: true,
        supports_scheduled: false,
        supports_receipts: false,
        credential_fields: FCM_FIELDS,
    },
    PushProviderDescriptor {
        code: "hms",
        display_name: "Huawei Push Kit",
        protocol_family: "huawei-push-kit-v1",
        api_origin: "https://push-api.cloud.huawei.com",
        platforms: &[PushPlatform::Android, PushPlatform::HarmonyOs],
        device_types: ANDROID_DEVICES,
        supports_batch: true,
        supports_topics: true,
        supports_scheduled: true,
        supports_receipts: true,
        credential_fields: HMS_FIELDS,
    },
    PushProviderDescriptor {
        code: "honor",
        display_name: "Honor Push Kit",
        protocol_family: "honor-push-kit-v1",
        api_origin: "https://push-drcn.hihonorcloud.com",
        platforms: &[PushPlatform::Android, PushPlatform::HarmonyOs],
        device_types: ANDROID_DEVICES,
        supports_batch: false,
        supports_topics: false,
        supports_scheduled: false,
        supports_receipts: false,
        credential_fields: HONOR_FIELDS,
    },
    PushProviderDescriptor {
        code: "xiaomi",
        display_name: "Xiaomi MiPush",
        protocol_family: "mipush-http-v3",
        api_origin: "https://api.xmpush.xiaomi.com",
        platforms: &[PushPlatform::Android],
        device_types: ANDROID_DEVICES,
        supports_batch: true,
        supports_topics: true,
        supports_scheduled: true,
        supports_receipts: true,
        credential_fields: XIAOMI_FIELDS,
    },
    PushProviderDescriptor {
        code: "oppo",
        display_name: "OPPO Push",
        protocol_family: "oppo-push-v1",
        api_origin: "https://api.push.oppomobile.com",
        platforms: &[PushPlatform::Android],
        device_types: ANDROID_DEVICES,
        supports_batch: true,
        supports_topics: false,
        supports_scheduled: true,
        supports_receipts: true,
        credential_fields: OPPO_FIELDS,
    },
    PushProviderDescriptor {
        code: "vivo",
        display_name: "vivo Push",
        protocol_family: "vivo-push-v2",
        api_origin: "https://api-push.vivo.com.cn",
        platforms: &[PushPlatform::Android],
        device_types: ANDROID_DEVICES,
        supports_batch: true,
        supports_topics: false,
        supports_scheduled: false,
        supports_receipts: true,
        credential_fields: VIVO_FIELDS,
    },
    PushProviderDescriptor {
        code: "meizu",
        display_name: "Meizu Flyme Push",
        protocol_family: "meizu-push-v1",
        api_origin: "https://api-push.meizu.com",
        platforms: &[PushPlatform::Android],
        device_types: ANDROID_DEVICES,
        supports_batch: true,
        supports_topics: false,
        supports_scheduled: true,
        supports_receipts: true,
        credential_fields: MEIZU_FIELDS,
    },
    PushProviderDescriptor {
        code: "web_push",
        display_name: "Web Push (RFC 8030 / RFC 8291 / VAPID)",
        protocol_family: "ietf-webpush-aes128gcm",
        api_origin: "https://fcm.googleapis.com",
        platforms: WEB_PLATFORMS,
        device_types: WEB_DEVICES,
        supports_batch: false,
        supports_topics: false,
        supports_scheduled: false,
        supports_receipts: false,
        credential_fields: WEB_PUSH_FIELDS,
    },
    PushProviderDescriptor {
        code: "wns",
        display_name: "Windows Push Notification Services (WNS)",
        protocol_family: "microsoft-wns-v1",
        api_origin: "https://login.live.com",
        platforms: &[PushPlatform::Windows],
        device_types: &[
            PushDeviceType::Desktop,
            PushDeviceType::Laptop,
            PushDeviceType::Tablet,
        ],
        supports_batch: false,
        supports_topics: true,
        supports_scheduled: false,
        supports_receipts: true,
        credential_fields: WNS_FIELDS,
    },
    PushProviderDescriptor {
        code: "amazon_sns",
        display_name: "Amazon SNS Mobile Push",
        protocol_family: "aws-sns-publish",
        api_origin: "https://sns.us-east-1.amazonaws.com",
        platforms: ALL_PLATFORMS,
        device_types: ALL_DEVICES,
        supports_batch: false,
        supports_topics: true,
        supports_scheduled: false,
        supports_receipts: true,
        credential_fields: SNS_FIELDS,
    },
    PushProviderDescriptor {
        code: "aliyun_push",
        display_name: "Alibaba Cloud Mobile Push (EMAS)",
        protocol_family: "aliyun-push-rpc",
        api_origin: "https://cloudpush.aliyuncs.com",
        platforms: ALL_PLATFORMS,
        device_types: ALL_DEVICES,
        supports_batch: true,
        supports_topics: true,
        supports_scheduled: true,
        supports_receipts: true,
        credential_fields: ALIYUN_FIELDS,
    },
];

/// Returns the built-in push provider registry.
#[must_use]
pub fn provider_registry() -> &'static [PushProviderDescriptor] {
    PROVIDERS
}

/// Looks up one provider descriptor by its stable code.
#[must_use]
pub fn provider_descriptor(code: &str) -> Option<&'static PushProviderDescriptor> {
    let normalized = code.trim().to_ascii_lowercase();
    PROVIDERS.iter().find(|entry| entry.code == normalized)
}

/// Returns whether a provider advertises support for a platform and device class.
#[must_use]
pub fn provider_supports(code: &str, platform: PushPlatform, device_type: PushDeviceType) -> bool {
    provider_descriptor(code).is_some_and(|descriptor| {
        descriptor.platforms.contains(&platform) && descriptor.device_types.contains(&device_type)
    })
}

/// Returns the provider codes that support a platform/device pair.
#[must_use]
pub fn providers_for_device(
    platform: PushPlatform,
    device_type: PushDeviceType,
) -> Vec<&'static str> {
    PROVIDERS
        .iter()
        .filter(|descriptor| {
            descriptor.platforms.contains(&platform)
                && descriptor.device_types.contains(&device_type)
        })
        .map(|descriptor| descriptor.code)
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn registry_covers_all_device_families() {
        for code in [
            "apns",
            "fcm",
            "hms",
            "honor",
            "xiaomi",
            "oppo",
            "vivo",
            "meizu",
            "web_push",
            "wns",
            "amazon_sns",
            "aliyun_push",
        ] {
            assert!(
                provider_descriptor(code).is_some(),
                "missing provider {code}"
            );
        }
        assert!(provider_supports(
            "apns",
            PushPlatform::Ios,
            PushDeviceType::Phone
        ));
        assert!(provider_supports(
            "fcm",
            PushPlatform::Android,
            PushDeviceType::Tablet
        ));
        assert!(provider_supports(
            "web_push",
            PushPlatform::Web,
            PushDeviceType::Web
        ));
        assert!(provider_supports(
            "wns",
            PushPlatform::Windows,
            PushDeviceType::Desktop
        ));
        assert!(provider_supports(
            "hms",
            PushPlatform::HarmonyOs,
            PushDeviceType::Watch
        ));
    }

    #[test]
    fn fcm_and_aggregators_cover_every_platform() {
        for code in ["fcm", "amazon_sns", "aliyun_push"] {
            let descriptor = provider_descriptor(code).expect("descriptor");
            for platform in ALL_PLATFORMS {
                assert!(
                    descriptor.platforms.contains(platform),
                    "{code} misses {}",
                    platform.as_str()
                );
            }
        }
    }

    #[test]
    fn rejection_result_preserves_retry_and_invalid_token_flags() {
        let result = PushDeliveryResult::rejected("Unregistered", "token gone", false, true);
        assert!(!result.accepted);
        assert!(!result.retryable);
        assert!(result.token_invalid);
    }
}

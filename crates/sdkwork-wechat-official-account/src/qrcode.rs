//! Official account parameterized QR code and short-link APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const QRCODE_CREATE_PATH: &str = "/cgi-bin/qrcode/create";
const SHOW_QRCODE_PATH: &str = "/cgi-bin/showqrcode";
const SHORTEN_GEN_PATH: &str = "/cgi-bin/shorten/gen";
const SHORTEN_FETCH_PATH: &str = "/cgi-bin/shorten/fetch";

/// Base URL of the public QR image renderer. Tickets are appended as the
/// `ticket` query parameter.
pub const SHOW_QRCODE_BASE_URL: &str = "https://mp.weixin.qq.com/cgi-bin/showqrcode";

/// Builds the public image URL for a QR ticket.
#[must_use]
pub fn show_qrcode_image_url(ticket: &str) -> String {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("ticket", ticket)
        .finish();
    format!("{SHOW_QRCODE_BASE_URL}?{query}")
}

/// QR scene description.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QrScene {
    /// Numeric scene id (temporary 32-bit, permanent 100000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<i64>,
    /// String scene value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_str: Option<String>,
}

/// QR action info.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QrActionInfo {
    /// Scene.
    pub scene: QrScene,
}

/// QR code creation request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QrCodeCreateRequest {
    /// Expiry seconds (temporary codes only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_seconds: Option<u32>,
    /// `QR_SCENE`, `QR_STR_SCENE`, `QR_LIMIT_SCENE`, or `QR_LIMIT_STR_SCENE`.
    pub action_name: String,
    /// Action info.
    pub action_info: QrActionInfo,
}

/// QR code creation response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct QrCodeCreateResponse {
    /// Ticket used to fetch the image.
    #[serde(default)]
    pub ticket: String,
    /// Expiry seconds.
    #[serde(default)]
    pub expire_seconds: u32,
    /// Decoded content URL.
    #[serde(default)]
    pub url: String,
}

/// Official account QR code API.
#[derive(Clone, Debug)]
pub struct QrCodeApi {
    app: WechatApp,
}

impl QrCodeApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Creates a QR code with an explicit request.
    pub async fn create(&self, request: &QrCodeCreateRequest) -> Result<QrCodeCreateResponse> {
        self.app
            .api()
            .post(QRCODE_CREATE_PATH, Query::new(), request)
            .await
    }

    /// Creates a temporary numeric-scene QR code.
    pub async fn create_temporary(
        &self,
        scene_id: i64,
        expire_seconds: u32,
    ) -> Result<QrCodeCreateResponse> {
        let request = QrCodeCreateRequest {
            expire_seconds: Some(expire_seconds),
            action_name: "QR_SCENE".to_string(),
            action_info: QrActionInfo {
                scene: QrScene {
                    scene_id: Some(scene_id),
                    scene_str: None,
                },
            },
        };
        self.create(&request).await
    }

    /// Creates a permanent numeric-scene QR code.
    pub async fn create_permanent(&self, scene_id: i64) -> Result<QrCodeCreateResponse> {
        let request = QrCodeCreateRequest {
            expire_seconds: None,
            action_name: "QR_LIMIT_SCENE".to_string(),
            action_info: QrActionInfo {
                scene: QrScene {
                    scene_id: Some(scene_id),
                    scene_str: None,
                },
            },
        };
        self.create(&request).await
    }

    /// Creates a temporary string-scene QR code.
    pub async fn create_temporary_str(
        &self,
        scene_str: &str,
        expire_seconds: u32,
    ) -> Result<QrCodeCreateResponse> {
        let request = QrCodeCreateRequest {
            expire_seconds: Some(expire_seconds),
            action_name: "QR_STR_SCENE".to_string(),
            action_info: QrActionInfo {
                scene: QrScene {
                    scene_id: None,
                    scene_str: Some(scene_str.to_string()),
                },
            },
        };
        self.create(&request).await
    }

    /// Creates a permanent string-scene QR code.
    pub async fn create_permanent_str(&self, scene_str: &str) -> Result<QrCodeCreateResponse> {
        let request = QrCodeCreateRequest {
            expire_seconds: None,
            action_name: "QR_LIMIT_STR_SCENE".to_string(),
            action_info: QrActionInfo {
                scene: QrScene {
                    scene_id: None,
                    scene_str: Some(scene_str.to_string()),
                },
            },
        };
        self.create(&request).await
    }

    /// Downloads the QR code image for a ticket.
    pub async fn show_qrcode(&self, ticket: &str) -> Result<Vec<u8>> {
        let query = Query::new().push("ticket", ticket.to_string());
        self.app
            .api()
            .get_no_token_binary(SHOW_QRCODE_PATH, query)
            .await
    }

    /// Converts a long URL to a short key.
    pub async fn shorten(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(SHORTEN_GEN_PATH, Query::new(), body)
            .await
    }

    /// Fetches the long URL for a short key.
    pub async fn fetch_shorten(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(SHORTEN_FETCH_PATH, Query::new(), body)
            .await
    }
}

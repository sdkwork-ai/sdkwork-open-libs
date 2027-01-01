//! Mini program code, URL Link, URL Scheme, and short-link APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const WXACODE_PATH: &str = "/wxa/getwxacode";
const WXACODE_UNLIMIT_PATH: &str = "/wxa/getwxacodeunlimit";
const QRCODE_PATH: &str = "/cgi-bin/wxaapp/createwxaqrcode";
const GENERATE_SCHEME_PATH: &str = "/wxa/generatescheme";
const QUERY_SCHEME_PATH: &str = "/wxa/queryscheme";
const GENERATE_URL_LINK_PATH: &str = "/wxa/generate_urllink";
const QUERY_URL_LINK_PATH: &str = "/wxa/query_urllink";
const SHORT_LINK_PATH: &str = "/wxa/genwxashortlink";
const NFC_SCHEME_PATH: &str = "/wxa/generatenfcscheme";

/// RGB color for QR codes.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rgb {
    /// Red channel.
    #[serde(default)]
    pub r: u8,
    /// Green channel.
    #[serde(default)]
    pub g: u8,
    /// Blue channel.
    #[serde(default)]
    pub b: u8,
}

/// Request for a limited mini program code.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WxaCodeRequest {
    /// Page path, without query parameters, e.g. `pages/index/index`.
    pub path: String,
    /// Code width in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Whether to use auto color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_color: Option<bool>,
    /// Custom line color, used when `auto_color` is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_color: Option<Rgb>,
    /// Whether to render a transparent background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_hyaline: Option<bool>,
}

/// Request for an unlimited mini program code.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UnlimitedWxaCodeRequest {
    /// Scene value, up to 32 visible characters.
    pub scene: String,
    /// Target page path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Code width in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Whether to use auto color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_color: Option<bool>,
    /// Custom line color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_color: Option<Rgb>,
    /// Whether to render a transparent background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_hyaline: Option<bool>,
    /// Whether to verify that the page exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_path: Option<bool>,
    /// Mini program version opened from outside WeChat (`release`, `trial`, `develop`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env_version: Option<String>,
}

/// Request for a simple QR code with a page path.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QrCodeRequest {
    /// Page path, without query parameters.
    pub path: String,
    /// Code width in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// Target mini program of a URL Scheme.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct JumpWxa {
    /// Page path without query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Query string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Version opened outside WeChat (`release`, `trial`, `develop`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env_version: Option<String>,
}

/// Request for generating a URL Scheme.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SchemeRequest {
    /// Target mini program.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_wxa: Option<JumpWxa>,
    /// Whether the scheme expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_expire: Option<bool>,
    /// Expiry type: 0 absolute time, 1 interval days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_type: Option<u32>,
    /// Absolute expiry Unix timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_time: Option<i64>,
    /// Expiry interval in days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_interval: Option<u32>,
}

/// Generated URL Scheme.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SchemeResponse {
    /// Generated open link.
    #[serde(default)]
    pub openlink: String,
}

/// Query result for a URL Scheme.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SchemeQueryResponse {
    /// Generated open link.
    #[serde(default)]
    pub openlink: String,
    /// Query string carried by the scheme.
    #[serde(default)]
    pub query: Option<String>,
}

/// Cloud development static website options for URL Link.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CloudBase {
    /// Cloud environment id.
    pub env: String,
    /// Custom domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// H5 page path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Query string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Resource appid used with batch cloud development.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_appid: Option<String>,
}

/// Request for generating a URL Link.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UrlLinkRequest {
    /// Page path without query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Query string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Expiry type: 0 absolute time, 1 interval days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_type: Option<u32>,
    /// Absolute expiry Unix timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_time: Option<i64>,
    /// Expiry interval in days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_interval: Option<u32>,
    /// Cloud development H5 options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_base: Option<CloudBase>,
    /// Version opened outside WeChat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env_version: Option<String>,
}

/// Generated URL Link.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UrlLinkResponse {
    /// Generated URL Link.
    #[serde(default)]
    pub url_link: String,
}

/// Query result for a URL Link.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UrlLinkQueryResponse {
    /// URL Link information.
    #[serde(default)]
    pub url_link_info: Option<Value>,
}

/// Request for generating a short link.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ShortLinkRequest {
    /// Target page URL (`pages/...` with query).
    pub page_url: String,
    /// Page title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_title: Option<String>,
    /// Whether the link is permanent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_permanent: Option<bool>,
    /// Expiry interval in days for non-permanent links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_interval: Option<u32>,
}

/// Generated short link.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShortLinkResponse {
    /// Short link URL.
    #[serde(default)]
    pub short_link: String,
}

/// Mini program code/link API.
#[derive(Clone, Debug)]
pub struct QrCodeApi {
    app: WechatApp,
}

impl QrCodeApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Generates a limited mini program code and returns image bytes.
    pub async fn get_wxa_code(&self, request: &WxaCodeRequest) -> Result<Vec<u8>> {
        self.app
            .api()
            .post_binary(WXACODE_PATH, Query::new(), request)
            .await
    }

    /// Generates an unlimited mini program code and returns image bytes.
    pub async fn get_wxa_code_unlimited(
        &self,
        request: &UnlimitedWxaCodeRequest,
    ) -> Result<Vec<u8>> {
        self.app
            .api()
            .post_binary(WXACODE_UNLIMIT_PATH, Query::new(), request)
            .await
    }

    /// Generates a simple QR code and returns image bytes.
    pub async fn create_qr_code(&self, request: &QrCodeRequest) -> Result<Vec<u8>> {
        self.app
            .api()
            .post_binary(QRCODE_PATH, Query::new(), request)
            .await
    }

    /// Generates a URL Scheme.
    pub async fn generate_scheme(&self, request: &SchemeRequest) -> Result<SchemeResponse> {
        self.app
            .api()
            .post(GENERATE_SCHEME_PATH, Query::new(), request)
            .await
    }

    /// Queries a URL Scheme.
    pub async fn query_scheme(&self, scheme: &str) -> Result<SchemeQueryResponse> {
        let body = serde_json::json!({ "scheme": scheme });
        self.app
            .api()
            .post(QUERY_SCHEME_PATH, Query::new(), &body)
            .await
    }

    /// Generates a URL Link.
    pub async fn generate_url_link(&self, request: &UrlLinkRequest) -> Result<UrlLinkResponse> {
        self.app
            .api()
            .post(GENERATE_URL_LINK_PATH, Query::new(), request)
            .await
    }

    /// Queries a URL Link.
    pub async fn query_url_link(&self, url_link: &str) -> Result<UrlLinkQueryResponse> {
        let body = serde_json::json!({ "url_link": url_link });
        self.app
            .api()
            .post(QUERY_URL_LINK_PATH, Query::new(), &body)
            .await
    }

    /// Generates a short link.
    pub async fn generate_short_link(
        &self,
        request: &ShortLinkRequest,
    ) -> Result<ShortLinkResponse> {
        self.app
            .api()
            .post(SHORT_LINK_PATH, Query::new(), request)
            .await
    }

    /// Calls the NFC scheme endpoint with an explicit JSON body.
    pub async fn generate_nfc_scheme(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(NFC_SCHEME_PATH, Query::new(), body)
            .await
    }
}

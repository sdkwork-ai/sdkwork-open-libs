//! Mini program temporary media upload and download APIs.

use serde::{Deserialize, Serialize};

use sdkwork_wechat_protocol::multipart::MultipartForm;
use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const MEDIA_UPLOAD_PATH: &str = "/cgi-bin/media/upload";
const MEDIA_GET_PATH: &str = "/cgi-bin/media/get";
const MEDIA_UPLOAD_IMG_PATH: &str = "/cgi-bin/media/uploadimg";

/// Temporary media upload response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaUploadResponse {
    /// Media type.
    #[serde(default, rename = "type")]
    pub media_type: String,
    /// Temporary media id.
    #[serde(default)]
    pub media_id: String,
    /// Creation timestamp.
    #[serde(default)]
    pub created_at: i64,
}

/// Uploaded article image response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UploadImageResponse {
    /// Image URL usable in articles.
    #[serde(default)]
    pub url: String,
}

/// Mini program temporary-media API.
#[derive(Clone, Debug)]
pub struct MediaApi {
    app: WechatApp,
}

impl MediaApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Uploads temporary media (`image`, `voice`, `video`, or `thumb`).
    pub async fn upload_temp_media(
        &self,
        media_type: &str,
        filename: &str,
        content_type: &str,
        data: impl Into<Vec<u8>>,
    ) -> Result<MediaUploadResponse> {
        let form = MultipartForm::new().file("media", filename, content_type, data);
        self.app
            .api()
            .post_multipart(
                MEDIA_UPLOAD_PATH,
                Query::new().push("type", media_type),
                &form,
            )
            .await
    }

    /// Downloads temporary media bytes.
    pub async fn get_temp_media(&self, media_id: &str) -> Result<Vec<u8>> {
        self.app
            .api()
            .get_binary(MEDIA_GET_PATH, Query::new().push("media_id", media_id))
            .await
    }

    /// Uploads an image used inside articles.
    pub async fn upload_image_for_article(
        &self,
        filename: &str,
        content_type: &str,
        data: impl Into<Vec<u8>>,
    ) -> Result<UploadImageResponse> {
        let form = MultipartForm::new().file("media", filename, content_type, data);
        self.app
            .api()
            .post_multipart(MEDIA_UPLOAD_IMG_PATH, Query::new(), &form)
            .await
    }
}

//! Official account temporary and permanent material APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::multipart::MultipartForm;
use sdkwork_wechat_protocol::{Query, Result, WechatApp};

use crate::types::MediaIdResponse;

const TEMP_UPLOAD_PATH: &str = "/cgi-bin/media/upload";
const TEMP_GET_PATH: &str = "/cgi-bin/media/get";
const HD_VOICE_PATH: &str = "/cgi-bin/media/get/jssdk";
const ADD_MATERIAL_PATH: &str = "/cgi-bin/material/add_material";
const GET_MATERIAL_PATH: &str = "/cgi-bin/material/get_material";
const DELETE_MATERIAL_PATH: &str = "/cgi-bin/material/del_material";
const MATERIAL_COUNT_PATH: &str = "/cgi-bin/material/get_materialcount";
const BATCH_GET_MATERIAL_PATH: &str = "/cgi-bin/material/batchget_material";
const UPLOAD_IMG_PATH: &str = "/cgi-bin/media/uploadimg";

/// Temporary media upload response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TempMediaResponse {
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

/// Permanent material add response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MaterialAddResponse {
    /// Permanent media id.
    #[serde(default)]
    pub media_id: String,
    /// Image URL (image materials only).
    #[serde(default)]
    pub url: Option<String>,
}

/// Permanent material counts.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MaterialCount {
    /// Number of voice materials.
    #[serde(default)]
    pub voice_count: i64,
    /// Number of video materials.
    #[serde(default)]
    pub video_count: i64,
    /// Number of image materials.
    #[serde(default)]
    pub image_count: i64,
    /// Number of news materials.
    #[serde(default)]
    pub news_count: i64,
}

/// Permanent material list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MaterialBatchResponse {
    /// Total materials of this type.
    #[serde(default)]
    pub total_count: i64,
    /// Number of items in this response.
    #[serde(default)]
    pub item_count: i64,
    /// Material items.
    #[serde(default)]
    pub item: Vec<Value>,
}

/// Uploaded article image URL.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UploadImageResponse {
    /// Image URL.
    #[serde(default)]
    pub url: String,
}

/// Official account material API.
#[derive(Clone, Debug)]
pub struct MaterialApi {
    app: WechatApp,
}

impl MaterialApi {
    /// Creates the API.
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
    ) -> Result<TempMediaResponse> {
        let form = MultipartForm::new().file("media", filename, content_type, data);
        self.app
            .api()
            .post_multipart(
                TEMP_UPLOAD_PATH,
                Query::new().push("type", media_type),
                &form,
            )
            .await
    }

    /// Downloads temporary media bytes.
    pub async fn get_temp_media(&self, media_id: &str) -> Result<Vec<u8>> {
        self.app
            .api()
            .get_binary(TEMP_GET_PATH, Query::new().push("media_id", media_id))
            .await
    }

    /// Downloads HD voice media (JSSDK format).
    pub async fn get_hd_voice(&self, media_id: &str) -> Result<Vec<u8>> {
        self.app
            .api()
            .get_binary(HD_VOICE_PATH, Query::new().push("media_id", media_id))
            .await
    }

    /// Uploads permanent material. `title` and `introduction` apply to video materials.
    pub async fn add_material(
        &self,
        media_type: &str,
        filename: &str,
        content_type: &str,
        data: impl Into<Vec<u8>>,
        title: Option<&str>,
        introduction: Option<&str>,
    ) -> Result<MaterialAddResponse> {
        let mut form = MultipartForm::new().file("media", filename, content_type, data);
        if let Some(title) = title {
            form = form.field("title", title);
        }
        if let Some(introduction) = introduction {
            form = form.field("introduction", introduction);
        }
        self.app
            .api()
            .post_multipart(
                ADD_MATERIAL_PATH,
                Query::new().push("type", media_type),
                &form,
            )
            .await
    }

    /// Reads permanent material as JSON (news or video metadata).
    pub async fn get_material_json(&self, media_id: &str) -> Result<Value> {
        let body = serde_json::json!({ "media_id": media_id });
        self.app
            .api()
            .post(GET_MATERIAL_PATH, Query::new(), &body)
            .await
    }

    /// Downloads permanent binary material (image, voice, thumb, or video file).
    pub async fn get_material_binary(&self, media_id: &str) -> Result<Vec<u8>> {
        let body = serde_json::json!({ "media_id": media_id });
        self.app
            .api()
            .post_binary(GET_MATERIAL_PATH, Query::new(), &body)
            .await
    }

    /// Deletes permanent material.
    pub async fn delete_material(&self, media_id: &str) -> Result<()> {
        let body = serde_json::json!({ "media_id": media_id });
        self.app
            .api()
            .post_ack(DELETE_MATERIAL_PATH, Query::new(), &body)
            .await
    }

    /// Returns permanent material counts by type.
    pub async fn get_material_count(&self) -> Result<MaterialCount> {
        self.app.api().get(MATERIAL_COUNT_PATH, Query::new()).await
    }

    /// Lists permanent materials of one type.
    pub async fn batch_get_material(
        &self,
        media_type: &str,
        offset: u32,
        count: u32,
    ) -> Result<MaterialBatchResponse> {
        let body = serde_json::json!({
            "type": media_type,
            "offset": offset,
            "count": count,
        });
        self.app
            .api()
            .post(BATCH_GET_MATERIAL_PATH, Query::new(), &body)
            .await
    }

    /// Uploads an image referenced by article content.
    pub async fn upload_image_for_article(
        &self,
        filename: &str,
        content_type: &str,
        data: impl Into<Vec<u8>>,
    ) -> Result<UploadImageResponse> {
        let form = MultipartForm::new().file("media", filename, content_type, data);
        self.app
            .api()
            .post_multipart(UPLOAD_IMG_PATH, Query::new(), &form)
            .await
    }

    /// Uploads mass-message news material.
    pub async fn add_news(&self, articles: &[crate::article::Article]) -> Result<MediaIdResponse> {
        let body = serde_json::json!({ "articles": articles });
        self.app
            .api()
            .post("/cgi-bin/media/uploadnews", Query::new(), &body)
            .await
    }
}

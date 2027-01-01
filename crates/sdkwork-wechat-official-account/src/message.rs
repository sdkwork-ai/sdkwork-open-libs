//! Official account message APIs: customer service, template/subscription, and mass send.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

use crate::OfficialAccountKind;

/// Customer-service message send path.
pub const CUSTOM_SEND_PATH: &str = "/cgi-bin/message/custom/send";
const CUSTOM_TYPING_PATH: &str = "/cgi-bin/message/custom/typing";
const TEMPLATE_SEND_PATH: &str = "/cgi-bin/message/template/send";
const SUBSCRIBE_SEND_PATH: &str = "/cgi-bin/message/template/subscribe";
const SUBSCRIBE_BIZ_SEND_PATH: &str = "/cgi-bin/message/subscribe/bizsend";
const SET_INDUSTRY_PATH: &str = "/cgi-bin/template/api_set_industry";
const GET_INDUSTRY_PATH: &str = "/cgi-bin/template/get_industry";
const GET_TEMPLATES_PATH: &str = "/cgi-bin/template/get_all_private_template";
const ADD_TEMPLATE_PATH: &str = "/cgi-bin/template/api_add_template";
const DELETE_TEMPLATE_PATH: &str = "/cgi-bin/template/del_private_template";
const AUTOREPLY_INFO_PATH: &str = "/cgi-bin/get_current_autoreply_info";
const MASS_SENDALL_PATH: &str = "/cgi-bin/message/mass/sendall";
const MASS_SEND_PATH: &str = "/cgi-bin/message/mass/send";
const MASS_PREVIEW_PATH: &str = "/cgi-bin/message/mass/preview";
const MASS_DELETE_PATH: &str = "/cgi-bin/message/mass/delete";
const MASS_GET_PATH: &str = "/cgi-bin/message/mass/get";
const MASS_SPEED_GET_PATH: &str = "/cgi-bin/message/mass/speed/get";
const MASS_SPEED_SET_PATH: &str = "/cgi-bin/message/mass/speed/set";

/// One article in a customer-service news message.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CustomNewsArticle {
    /// Title.
    pub title: String,
    /// Description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Article URL.
    pub url: String,
    /// Thumbnail image URL.
    pub picurl: String,
}

/// Mini program reference embedded in a template message.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MiniprogramRef {
    /// Mini program app id.
    pub appid: String,
    /// Page path.
    pub pagepath: String,
}

/// Request to send a template message (service account).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TemplateMessageRequest {
    /// Recipient openid.
    pub touser: String,
    /// Template id.
    pub template_id: String,
    /// Optional link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional mini program target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miniprogram: Option<MiniprogramRef>,
    /// Template data keyed by placeholder name.
    pub data: Value,
    /// Optional client message id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_msg_id: Option<String>,
}

/// Response for sending a template message.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemplateSendResponse {
    /// WeChat message id.
    #[serde(default)]
    pub msgid: i64,
}

/// One chosen template entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrivateTemplate {
    /// Template id.
    #[serde(default)]
    pub template_id: String,
    /// Template title.
    #[serde(default)]
    pub title: String,
    /// Primary industry.
    #[serde(default)]
    pub primary_industry: String,
    /// Deputy industry.
    #[serde(default)]
    pub deputy_industry: String,
    /// Template content.
    #[serde(default)]
    pub content: String,
    /// Example content.
    #[serde(default)]
    pub example: String,
}

/// Template list response.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TemplateListResponse {
    /// Chosen templates.
    #[serde(default)]
    pub template_list: Vec<PrivateTemplate>,
}

/// Response for adding a template.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AddTemplateResponse {
    /// Template id.
    #[serde(default)]
    pub template_id: String,
}

/// One-time subscription notification request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SubscribeNotificationRequest {
    /// Recipient openid.
    pub touser: String,
    /// Template id.
    pub template_id: String,
    /// Optional link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Scene value (for example `1000`).
    pub scene: String,
    /// Message title.
    pub title: String,
    /// Template data keyed by placeholder name.
    pub data: Value,
}

/// Subscription notification via the newer `subscribe/bizsend` endpoint.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SubscribeBizSendRequest {
    /// Recipient openid.
    pub touser: String,
    /// Template id.
    pub template_id: String,
    /// Optional page path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Target mini program version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miniprogram_state: Option<String>,
    /// Language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Template data.
    pub data: Value,
}

/// Mass-message audience filter.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MassFilter {
    /// Whether to send to all followers.
    pub is_to_all: bool,
    /// Tag id when not sending to all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_id: Option<i64>,
}

/// Media-id payload.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MassMediaId {
    /// Media id.
    pub media_id: String,
}

/// Text payload.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MassText {
    /// Text content.
    pub content: String,
}

/// Mini program video payload.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MassMpVideo {
    /// Video media id.
    pub media_id: String,
    /// Thumbnail media id.
    pub thumb_media_id: String,
    /// Optional title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Card payload.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MassWxCard {
    /// Card id.
    pub card_id: String,
}

/// Mass send request (used for tag broadcast and openid list send).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MassSendRequest {
    /// Audience filter for `sendall`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<MassFilter>,
    /// Recipient openids for `send`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touser: Option<Vec<String>>,
    /// Message type: `mpnews`, `text`, `voice`, `image`, `mpvideo`, or `wxcard`.
    pub msgtype: String,
    /// News payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mpnews: Option<MassMediaId>,
    /// Text payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<MassText>,
    /// Voice payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<MassMediaId>,
    /// Image payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<MassMediaId>,
    /// Video payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mpvideo: Option<MassMpVideo>,
    /// Card payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wxcard: Option<MassWxCard>,
    /// Whether to ignore articles that exceed the daily limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_ignore_reprint: Option<u8>,
    /// Client message id (used to prevent duplicates).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clientmsgid: Option<String>,
}

/// Mass send response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MassSendResponse {
    /// Message id.
    #[serde(default)]
    pub msg_id: i64,
    /// Message data id.
    #[serde(default)]
    pub msg_data_id: i64,
}

/// Mass preview request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MassPreviewRequest {
    /// Recipient openid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touser: Option<String>,
    /// Recipient WeChat id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub towxname: Option<String>,
    /// Message type.
    pub msgtype: String,
    /// News payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mpnews: Option<MassMediaId>,
    /// Text payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<MassText>,
    /// Voice payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<MassMediaId>,
    /// Image payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<MassMediaId>,
    /// Video payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mpvideo: Option<MassMpVideo>,
    /// Card payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wxcard: Option<MassWxCard>,
}

/// Official account message API.
#[derive(Clone, Debug)]
pub struct MessageApi {
    app: WechatApp,
    kind: OfficialAccountKind,
}

impl MessageApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp, kind: OfficialAccountKind) -> Self {
        Self { app, kind }
    }

    /// Returns the operated account type.
    #[must_use]
    pub fn kind(&self) -> OfficialAccountKind {
        self.kind
    }

    async fn send_custom(&self, body: &Value) -> Result<()> {
        self.app
            .api()
            .post_ack(CUSTOM_SEND_PATH, Query::new(), body)
            .await
    }

    /// Sends a text customer-service message.
    pub async fn send_custom_text(&self, openid: &str, content: &str) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "text",
            "text": { "content": content },
        }))
        .await
    }

    /// Sends an image customer-service message.
    pub async fn send_custom_image(&self, openid: &str, media_id: &str) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "image",
            "image": { "media_id": media_id },
        }))
        .await
    }

    /// Sends a voice customer-service message.
    pub async fn send_custom_voice(&self, openid: &str, media_id: &str) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "voice",
            "voice": { "media_id": media_id },
        }))
        .await
    }

    /// Sends a video customer-service message.
    pub async fn send_custom_video(
        &self,
        openid: &str,
        media_id: &str,
        thumb_media_id: &str,
        title: &str,
        description: &str,
    ) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "video",
            "video": {
                "media_id": media_id,
                "thumb_media_id": thumb_media_id,
                "title": title,
                "description": description,
            },
        }))
        .await
    }

    /// Sends a music customer-service message.
    pub async fn send_custom_music(
        &self,
        openid: &str,
        music_url: &str,
        hq_music_url: &str,
        thumb_media_id: &str,
        title: &str,
        description: &str,
    ) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "music",
            "music": {
                "musicurl": music_url,
                "hqmusicurl": hq_music_url,
                "thumb_media_id": thumb_media_id,
                "title": title,
                "description": description,
            },
        }))
        .await
    }

    /// Sends a news customer-service message.
    pub async fn send_custom_news(
        &self,
        openid: &str,
        articles: &[CustomNewsArticle],
    ) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "news",
            "news": { "articles": articles },
        }))
        .await
    }

    /// Sends an mpnews customer-service message.
    pub async fn send_custom_mpnews(&self, openid: &str, media_id: &str) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "mpnews",
            "mpnews": { "media_id": media_id },
        }))
        .await
    }

    /// Sends a mini program page customer-service message.
    pub async fn send_custom_miniprogram_page(
        &self,
        openid: &str,
        title: &str,
        appid: &str,
        pagepath: &str,
        thumb_media_id: &str,
    ) -> Result<()> {
        self.send_custom(&serde_json::json!({
            "touser": openid,
            "msgtype": "miniprogrampage",
            "miniprogrampage": {
                "title": title,
                "appid": appid,
                "pagepath": pagepath,
                "thumb_media_id": thumb_media_id,
            },
        }))
        .await
    }

    /// Sends an arbitrary customer-service message body.
    pub async fn send_custom_raw(&self, body: &Value) -> Result<()> {
        self.send_custom(body).await
    }

    /// Sets the typing indicator for a customer-service conversation.
    pub async fn custom_typing(&self, openid: &str, command: &str) -> Result<()> {
        let body = serde_json::json!({ "touser": openid, "command": command });
        self.app
            .api()
            .post_ack(CUSTOM_TYPING_PATH, Query::new(), &body)
            .await
    }

    /// Sets the account industries used by template messages.
    pub async fn set_industry(&self, industry_id1: &str, industry_id2: &str) -> Result<()> {
        let body = serde_json::json!({
            "industry_id1": industry_id1,
            "industry_id2": industry_id2,
        });
        self.app
            .api()
            .post_ack(SET_INDUSTRY_PATH, Query::new(), &body)
            .await
    }

    /// Reads the current industries.
    pub async fn get_industry(&self) -> Result<Value> {
        self.app.api().get(GET_INDUSTRY_PATH, Query::new()).await
    }

    /// Lists chosen template messages.
    pub async fn get_all_private_templates(&self) -> Result<Vec<PrivateTemplate>> {
        let response: TemplateListResponse =
            self.app.api().get(GET_TEMPLATES_PATH, Query::new()).await?;
        Ok(response.template_list)
    }

    /// Adds a template by short id.
    pub async fn add_template(&self, template_short_id: &str) -> Result<AddTemplateResponse> {
        let body = serde_json::json!({ "template_short_id": template_short_id });
        self.app
            .api()
            .post(ADD_TEMPLATE_PATH, Query::new(), &body)
            .await
    }

    /// Deletes a template.
    pub async fn delete_template(&self, template_id: &str) -> Result<()> {
        let body = serde_json::json!({ "template_id": template_id });
        self.app
            .api()
            .post_ack(DELETE_TEMPLATE_PATH, Query::new(), &body)
            .await
    }

    /// Sends a template message (service account).
    pub async fn send_template(
        &self,
        request: &TemplateMessageRequest,
    ) -> Result<TemplateSendResponse> {
        self.app
            .api()
            .post(TEMPLATE_SEND_PATH, Query::new(), request)
            .await
    }

    /// Sends a one-time subscription notification.
    pub async fn send_subscribe_notification(
        &self,
        request: &SubscribeNotificationRequest,
    ) -> Result<()> {
        self.app
            .api()
            .post_ack(SUBSCRIBE_SEND_PATH, Query::new(), request)
            .await
    }

    /// Sends a subscription notification through the newer business endpoint.
    pub async fn send_subscribe_biz(&self, request: &SubscribeBizSendRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(SUBSCRIBE_BIZ_SEND_PATH, Query::new(), request)
            .await
    }

    /// Reads the current auto-reply rules.
    pub async fn get_autoreply_info(&self) -> Result<Value> {
        self.app.api().get(AUTOREPLY_INFO_PATH, Query::new()).await
    }

    /// Sends a mass message to all followers or one tag.
    pub async fn send_mass_by_tag(&self, request: &MassSendRequest) -> Result<MassSendResponse> {
        self.app
            .api()
            .post(MASS_SENDALL_PATH, Query::new(), request)
            .await
    }

    /// Sends a mass message to an explicit openid list.
    pub async fn send_mass_by_openids(
        &self,
        request: &MassSendRequest,
    ) -> Result<MassSendResponse> {
        self.app
            .api()
            .post(MASS_SEND_PATH, Query::new(), request)
            .await
    }

    /// Previews a mass message.
    pub async fn preview_mass(&self, request: &MassPreviewRequest) -> Result<Value> {
        self.app
            .api()
            .post(MASS_PREVIEW_PATH, Query::new(), request)
            .await
    }

    /// Deletes a mass message.
    pub async fn delete_mass(&self, msg_id: i64) -> Result<()> {
        let body = serde_json::json!({ "msg_id": msg_id });
        self.app
            .api()
            .post_ack(MASS_DELETE_PATH, Query::new(), &body)
            .await
    }

    /// Queries mass message status.
    pub async fn get_mass_status(&self, msg_id: i64) -> Result<Value> {
        let body = serde_json::json!({ "msg_id": msg_id });
        self.app
            .api()
            .post(MASS_GET_PATH, Query::new(), &body)
            .await
    }

    /// Reads the current mass send speed.
    pub async fn get_mass_speed(&self) -> Result<Value> {
        self.app.api().get(MASS_SPEED_GET_PATH, Query::new()).await
    }

    /// Sets the mass send speed.
    pub async fn set_mass_speed(&self, speed: u32) -> Result<()> {
        let body = serde_json::json!({ "speed": speed });
        self.app
            .api()
            .post_ack(MASS_SPEED_SET_PATH, Query::new(), &body)
            .await
    }
}

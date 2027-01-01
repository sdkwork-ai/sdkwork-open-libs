//! Mini program subscribe-message APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const SUBSCRIBE_SEND_PATH: &str = "/cgi-bin/message/subscribe/send";
const GET_TEMPLATE_PATH: &str = "/wxaapi/newtmpl/gettemplate";
const GET_CATEGORY_PATH: &str = "/wxaapi/newtmpl/getcategory";
const GET_PUB_TEMPLATE_TITLES_PATH: &str = "/wxaapi/newtmpl/getpubtemplatetitles";
const GET_PUB_TEMPLATE_KEYWORDS_PATH: &str = "/wxaapi/newtmpl/getpubtemplatekeywords";
const ADD_TEMPLATE_PATH: &str = "/wxaapi/newtmpl/addtemplate";
const DELETE_TEMPLATE_PATH: &str = "/wxaapi/newtmpl/deltemplate";

/// Request to send a subscribe message.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SubscribeMessageRequest {
    /// Recipient openid.
    pub touser: String,
    /// Template id (`priTmplId`).
    pub template_id: String,
    /// Page path shown after opening the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Target mini program version (`developer`, `trial`, `formal`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miniprogram_state: Option<String>,
    /// Language (`zh_CN`, `en_US`, `zh_HK`, `zh_TW`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Template data keyed by keyword, e.g. `{"thing1":{"value":"..."}}`.
    pub data: Value,
}

/// One chosen subscribe message template.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribeTemplate {
    /// Template id used when sending messages.
    #[serde(default, rename = "priTmplId")]
    pub pri_tmpl_id: String,
    /// Template title.
    #[serde(default)]
    pub title: String,
    /// Template content.
    #[serde(default)]
    pub content: String,
    /// Content example.
    #[serde(default)]
    pub example: String,
    /// Template type: 2 one-time, 3 long-term.
    #[serde(default, rename = "type")]
    pub template_type: i64,
    /// Enumerated keyword values.
    #[serde(default, rename = "keywordEnumValueList")]
    pub keyword_enum_value_list: Vec<KeywordEnumValue>,
}

/// Enumerated value range for one keyword.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeywordEnumValue {
    /// Keyword code.
    #[serde(default, rename = "keywordCode")]
    pub keyword_code: String,
    /// Allowed values.
    #[serde(default, rename = "enumValueList")]
    pub enum_value_list: Vec<String>,
}

#[derive(Deserialize)]
struct TemplateListResponse {
    #[serde(default)]
    data: Vec<SubscribeTemplate>,
}

/// Mini program category used to browse public templates.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribeCategory {
    /// Category id.
    #[serde(default)]
    pub id: i64,
    /// Category name.
    #[serde(default)]
    pub name: String,
}

#[derive(Deserialize)]
struct CategoryListResponse {
    #[serde(default)]
    data: Vec<SubscribeCategory>,
}

/// Public template title entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PubTemplateTitle {
    /// Template title id.
    #[serde(default)]
    pub tid: String,
    /// Template title.
    #[serde(default)]
    pub title: String,
    /// Template type.
    #[serde(default, rename = "type")]
    pub template_type: i64,
    /// Category id.
    #[serde(default, rename = "categoryId")]
    pub category_id: i64,
}

/// Public template title page.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct PubTemplateTitlePage {
    /// Total count.
    #[serde(default)]
    pub count: i64,
    /// Page entries.
    #[serde(default)]
    pub data: Vec<PubTemplateTitle>,
}

/// Public template keyword.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PubTemplateKeyword {
    /// Keyword id (`kid`).
    #[serde(default)]
    pub kid: i64,
    /// Keyword name.
    #[serde(default)]
    pub name: String,
    /// Example value.
    #[serde(default)]
    pub example: String,
    /// Validation rule.
    #[serde(default)]
    pub rule: String,
}

/// Public template keyword page.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct PubTemplateKeywordPage {
    /// Total count.
    #[serde(default)]
    pub count: i64,
    /// Keyword entries.
    #[serde(default)]
    pub data: Vec<PubTemplateKeyword>,
}

/// Request to add a template from the public template library.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AddTemplateRequest {
    /// Public template title id.
    pub tid: String,
    /// Selected keyword ids in display order (2 to 5 keywords).
    #[serde(rename = "kidList")]
    pub kid_list: Vec<i64>,
    /// Service-scenario description, at most 15 characters.
    #[serde(rename = "sceneDesc")]
    pub scene_desc: String,
}

/// Response for adding a template.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AddTemplateResponse {
    /// Newly added template id.
    #[serde(default, rename = "priTmplId")]
    pub pri_tmpl_id: String,
}

/// Mini program message API.
#[derive(Clone, Debug)]
pub struct MessageApi {
    app: WechatApp,
}

impl MessageApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Sends a subscribe message to one user.
    pub async fn send_subscribe_message(&self, request: &SubscribeMessageRequest) -> Result<()> {
        self.app
            .api()
            .post_ack(SUBSCRIBE_SEND_PATH, Query::new(), request)
            .await
    }

    /// Lists templates chosen by this mini program.
    pub async fn get_templates(&self) -> Result<Vec<SubscribeTemplate>> {
        let response: TemplateListResponse =
            self.app.api().get(GET_TEMPLATE_PATH, Query::new()).await?;
        Ok(response.data)
    }

    /// Lists mini program categories usable for public templates.
    pub async fn get_categories(&self) -> Result<Vec<SubscribeCategory>> {
        let response: CategoryListResponse =
            self.app.api().get(GET_CATEGORY_PATH, Query::new()).await?;
        Ok(response.data)
    }

    /// Lists public template titles under categories.
    pub async fn get_pub_template_titles(
        &self,
        category_ids: &[i64],
        start: u32,
        limit: u32,
    ) -> Result<PubTemplateTitlePage> {
        let ids = category_ids
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let query = Query::new()
            .push("ids", ids)
            .push("start", start.to_string())
            .push("limit", limit.to_string());
        self.app
            .api()
            .get(GET_PUB_TEMPLATE_TITLES_PATH, query)
            .await
    }

    /// Lists keywords of one public template title.
    pub async fn get_pub_template_keywords(&self, tid: &str) -> Result<PubTemplateKeywordPage> {
        let query = Query::new().push("tid", tid.to_string());
        self.app
            .api()
            .get(GET_PUB_TEMPLATE_KEYWORDS_PATH, query)
            .await
    }

    /// Adds a template from the public library.
    pub async fn add_template(&self, request: &AddTemplateRequest) -> Result<AddTemplateResponse> {
        self.app
            .api()
            .post(ADD_TEMPLATE_PATH, Query::new(), request)
            .await
    }

    /// Deletes a chosen template.
    pub async fn delete_template(&self, pri_tmpl_id: &str) -> Result<()> {
        let body = serde_json::json!({ "priTmplId": pri_tmpl_id });
        self.app
            .api()
            .post_ack(DELETE_TEMPLATE_PATH, Query::new(), &body)
            .await
    }
}

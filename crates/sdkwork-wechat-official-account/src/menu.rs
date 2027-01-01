//! Official account custom-menu APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

use crate::OfficialAccountKind;

/// Custom-menu create path.
pub const CREATE_PATH: &str = "/cgi-bin/menu/create";
/// Custom-menu read path.
pub const GET_PATH: &str = "/cgi-bin/menu/get";
/// Custom-menu delete path.
pub const DELETE_PATH: &str = "/cgi-bin/menu/delete";
const SELF_MENU_PATH: &str = "/cgi-bin/get_current_selfmenu_info";
const ADD_CONDITIONAL_PATH: &str = "/cgi-bin/menu/addconditional";
const DELETE_CONDITIONAL_PATH: &str = "/cgi-bin/menu/delconditional";
const TRY_MATCH_PATH: &str = "/cgi-bin/menu/trymatch";

/// One custom-menu button.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MenuButton {
    /// Button type (`click`, `view`, `miniprogram`, and other official types).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub button_type: Option<String>,
    /// Button name.
    #[serde(default)]
    pub name: String,
    /// Key returned in click events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Web URL for `view` buttons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Media id for `media_id`/`view_limited` buttons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_id: Option<String>,
    /// Mini program app id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appid: Option<String>,
    /// Mini program page path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagepath: Option<String>,
    /// Article id for `article_id` buttons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_id: Option<String>,
    /// Sub-buttons (at most five).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_button: Vec<MenuButton>,
}

/// A custom menu.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Menu {
    /// Top-level buttons (one to three).
    pub button: Vec<MenuButton>,
}

/// Personalized menu match rule.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MatchRule {
    /// Tag id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_id: Option<String>,
    /// Sex: 1 male, 2 female.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sex: Option<String>,
    /// Country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Province.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub province: Option<String>,
    /// City.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Client platform type (1 iOS, 2 Android).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_platform_type: Option<String>,
    /// Language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// Personalized menu.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ConditionalMenu {
    /// Buttons.
    pub button: Vec<MenuButton>,
    /// Match rule.
    #[serde(rename = "matchrule")]
    pub match_rule: MatchRule,
}

/// Response of adding a personalized menu.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ConditionalMenuResponse {
    /// Menu id.
    #[serde(default)]
    pub menuid: String,
}

/// Official account custom-menu API.
#[derive(Clone, Debug)]
pub struct MenuApi {
    app: WechatApp,
    kind: OfficialAccountKind,
}

impl MenuApi {
    /// Creates the API.
    #[must_use]
    pub fn new(app: WechatApp, kind: OfficialAccountKind) -> Self {
        Self { app, kind }
    }

    /// Returns the account type this API operates on.
    #[must_use]
    pub fn kind(&self) -> OfficialAccountKind {
        self.kind
    }

    /// Creates a custom menu.
    pub async fn create(&self, menu: &Menu) -> Result<()> {
        self.app
            .api()
            .post_ack(CREATE_PATH, Query::new(), menu)
            .await
    }

    /// Creates a custom menu from an explicit provider payload.
    ///
    /// Use this when the caller preserves provider action types that the
    /// typed [`Menu`] model does not represent yet.
    pub async fn create_raw(&self, body: &Value) -> Result<()> {
        self.app
            .api()
            .post_ack(CREATE_PATH, Query::new(), body)
            .await
    }

    /// Reads the current menu configuration.
    pub async fn get(&self) -> Result<Value> {
        self.app.api().get(GET_PATH, Query::new()).await
    }

    /// Deletes the custom menu and all personalized menus.
    pub async fn delete(&self) -> Result<()> {
        self.app.api().get_ack(DELETE_PATH, Query::new()).await
    }

    /// Reads the current self-menu information.
    pub async fn get_self_menu_info(&self) -> Result<Value> {
        self.app.api().get(SELF_MENU_PATH, Query::new()).await
    }

    /// Creates a personalized menu.
    pub async fn add_conditional(&self, menu: &ConditionalMenu) -> Result<ConditionalMenuResponse> {
        self.app
            .api()
            .post(ADD_CONDITIONAL_PATH, Query::new(), menu)
            .await
    }

    /// Deletes a personalized menu.
    pub async fn delete_conditional(&self, menu_id: &str) -> Result<()> {
        let body = serde_json::json!({ "menuid": menu_id });
        self.app
            .api()
            .post_ack(DELETE_CONDITIONAL_PATH, Query::new(), &body)
            .await
    }

    /// Tests personalized menu matching for a follower.
    pub async fn try_match(&self, user_id: &str) -> Result<Value> {
        let body = serde_json::json!({ "user_id": user_id });
        self.app
            .api()
            .post(TRY_MATCH_PATH, Query::new(), &body)
            .await
    }
}

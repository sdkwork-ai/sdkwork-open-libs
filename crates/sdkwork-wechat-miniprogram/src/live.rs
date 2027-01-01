//! Mini program live-streaming APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use sdkwork_wechat_protocol::{Query, Result, WechatApp};

const ROOM_CREATE_PATH: &str = "/wxaapi/broadcast/room/create";
const LIVE_INFO_PATH: &str = "/wxa/business/getliveinfo";
const ROOM_DELETE_PATH: &str = "/wxaapi/broadcast/room/deleteroom";
const ROOM_ADD_GOODS_PATH: &str = "/wxaapi/broadcast/room/addgoods";
const GOODS_PUSH_PATH: &str = "/wxaapi/broadcast/goods/push";
const GOODS_UPDATE_PATH: &str = "/wxaapi/broadcast/goods/update";
const GOODS_WAREHOUSE_PATH: &str = "/wxa/business/getgoodswarehouse";
const GOODS_APPROVED_PATH: &str = "/wxaapi/broadcast/goods/getapproved";
const GOODS_DELETE_PATH: &str = "/wxaapi/broadcast/goods/delete";

/// Request to create a live room.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CreateLiveRoomRequest {
    /// Room name.
    pub name: String,
    /// Cover image URL.
    #[serde(rename = "coverImg")]
    pub cover_img: String,
    /// Start time (Unix seconds).
    #[serde(rename = "startTime")]
    pub start_time: i64,
    /// End time (Unix seconds).
    #[serde(rename = "endTime")]
    pub end_time: i64,
    /// Anchor display name.
    #[serde(rename = "anchorName")]
    pub anchor_name: String,
    /// Goods ids to present.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<u32>,
    /// Share cover image URL.
    #[serde(rename = "shareImg", skip_serializing_if = "Option::is_none")]
    pub share_img: Option<String>,
    /// Live type: 0 video and voice, 1 voice only.
    #[serde(rename = "liveType", skip_serializing_if = "Option::is_none")]
    pub live_type: Option<u32>,
}

/// Live room list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LiveRoomListResponse {
    /// Room entries.
    #[serde(default, rename = "room_info")]
    pub room_info: Vec<Value>,
    /// Total number of rooms.
    #[serde(default)]
    pub total: i64,
}

/// Live goods list response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LiveGoodsListResponse {
    /// Goods entries.
    #[serde(default, rename = "goods_info")]
    pub goods_info: Vec<Value>,
    /// Total number of goods.
    #[serde(default)]
    pub total: i64,
}

/// Mini program live API.
#[derive(Clone, Debug)]
pub struct LiveApi {
    app: WechatApp,
}

impl LiveApi {
    /// Creates the API over an application handle.
    #[must_use]
    pub fn new(app: WechatApp) -> Self {
        Self { app }
    }

    /// Creates a live room.
    pub async fn create_room(&self, request: &CreateLiveRoomRequest) -> Result<Value> {
        self.app
            .api()
            .post(ROOM_CREATE_PATH, Query::new(), request)
            .await
    }

    /// Lists live rooms and replays.
    pub async fn get_live_info(&self, start: u32, limit: u32) -> Result<LiveRoomListResponse> {
        let body = serde_json::json!({ "start": start, "limit": limit });
        self.app
            .api()
            .post(LIVE_INFO_PATH, Query::new(), &body)
            .await
    }

    /// Deletes a live room.
    pub async fn delete_room(&self, room_id: i64) -> Result<()> {
        let body = serde_json::json!({ "id": room_id });
        self.app
            .api()
            .post_ack(ROOM_DELETE_PATH, Query::new(), &body)
            .await
    }

    /// Imports goods into a live room.
    pub async fn add_goods(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(ROOM_ADD_GOODS_PATH, Query::new(), body)
            .await
    }

    /// Pushes goods during a live session.
    pub async fn push_goods(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(GOODS_PUSH_PATH, Query::new(), body)
            .await
    }

    /// Updates live goods.
    pub async fn update_goods(&self, body: &Value) -> Result<Value> {
        self.app
            .api()
            .post(GOODS_UPDATE_PATH, Query::new(), body)
            .await
    }

    /// Lists goods in the live goods warehouse.
    pub async fn get_goods_warehouse(
        &self,
        page: u32,
        page_size: u32,
    ) -> Result<LiveGoodsListResponse> {
        let body = serde_json::json!({ "page": page, "pageSize": page_size });
        self.app
            .api()
            .post(GOODS_WAREHOUSE_PATH, Query::new(), &body)
            .await
    }

    /// Lists approved live goods.
    pub async fn get_approved_goods(
        &self,
        page: u32,
        page_size: u32,
    ) -> Result<LiveGoodsListResponse> {
        let body = serde_json::json!({ "page": page, "pageSize": page_size });
        self.app
            .api()
            .post(GOODS_APPROVED_PATH, Query::new(), &body)
            .await
    }

    /// Deletes live goods.
    pub async fn delete_goods(&self, goods_id: i64) -> Result<()> {
        let body = serde_json::json!({ "goodsId": goods_id });
        self.app
            .api()
            .post_ack(GOODS_DELETE_PATH, Query::new(), &body)
            .await
    }
}

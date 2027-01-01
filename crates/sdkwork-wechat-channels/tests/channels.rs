//! Integration tests for this crate.

use std::sync::Arc;

use sdkwork_wechat_channels::ChannelsClient;
use sdkwork_wechat_channels::compass::DateRequest;
use sdkwork_wechat_channels::local_life::{ProductIdRequest, UploadVoucherCodesRequest};
use sdkwork_wechat_channels::window::{AddWindowProductRequest, GetWindowProductListRequest};
use sdkwork_wechat_protocol::test_support::MockTransport;
use sdkwork_wechat_protocol::{AppCredentials, Result, WechatApp, WechatConfig};
use serde_json::Value;

fn client(transport: Arc<MockTransport>) -> ChannelsClient {
    ChannelsClient::new(WechatApp::with_static_token(
        AppCredentials::direct("wx_channels", "secret_demo"),
        "token_demo",
        transport,
        WechatConfig::default(),
    ))
}

#[tokio::test]
async fn live_record_list_uses_expected_path() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","live_list":[{"export_id":"live_1","description":"demo","cover_url":"url","nickname":"nick","head_url":"head"}]}))?;
    let response = client(transport.clone())
        .live()
        .get_finder_live_record_list()
        .await?;
    assert_eq!(response.live_list[0].export_id, "live_1");
    let request = transport.last_request().ok_or_else(|| {
        sdkwork_wechat_protocol::Error::InvalidResponse("missing request".to_string())
    })?;
    assert!(
        request
            .url
            .ends_with("/channels/ec/finderlive/getfinderliverecordlist?access_token=token_demo")
    );
    Ok(())
}

#[tokio::test]
async fn window_operations_post_expected_payloads() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","total_num":1}))?;
    let api = client(transport.clone()).window();
    api.add_window_product(&AddWindowProductRequest {
        product_id: 123,
        appid: "wx_shop".to_string(),
        is_hide_for_window: Some(false),
    })
    .await?;
    api.get_window_product_list(&GetWindowProductListRequest {
        page_size: 20,
        need_total_num: Some(true),
        ..GetWindowProductListRequest::default()
    })
    .await?;
    let requests = transport.requests();
    assert!(requests[0].url.contains("/channels/ec/window/product/add"));
    assert!(
        requests[1]
            .url
            .contains("/channels/ec/window/product/list/get")
    );
    let body: Value = serde_json::from_slice(&requests[0].body.clone().unwrap_or_default())?;
    assert_eq!(body["product_id"], 123);
    assert_eq!(body["appid"], "wx_shop");
    Ok(())
}

#[tokio::test]
async fn local_life_product_and_voucher_calls_use_expected_paths() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","product_id":"p1","total_count":1,"success_count":1,"success_codes":["A1"]}))?;
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok"}))?;
    let api = client(transport.clone()).local_life();
    api.list_product(&ProductIdRequest {
        product_id: "p1".to_string(),
    })
    .await?;
    let uploaded = api
        .upload_voucher_codes(&UploadVoucherCodesRequest {
            product_id: "p1".to_string(),
            sku_id: "s1".to_string(),
            codes: vec!["A1".to_string()],
        })
        .await?;
    assert_eq!(uploaded.success_count, 1);
    api.consume_voucher(&serde_json::json!({"consume_request_no":"req1"}))
        .await?;
    let requests = transport.requests();
    assert!(requests[0].url.contains("/channels/ec/product/listing"));
    assert!(
        requests[1]
            .url
            .contains("/channels/ec/voucher/codes/upload")
    );
    assert!(requests[2].url.contains("/channels/ec/voucher/consume"));
    Ok(())
}

#[tokio::test]
async fn compass_overall_posts_date() -> Result<()> {
    let transport = Arc::new(MockTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","data":{"pay_gmv":100}}))?;
    let response = client(transport.clone())
        .compass()
        .get_finder_overall(&DateRequest {
            ds: "20240520".to_string(),
        })
        .await?;
    assert_eq!(
        response
            .data
            .as_ref()
            .and_then(|data| data["pay_gmv"].as_i64()),
        Some(100)
    );
    Ok(())
}

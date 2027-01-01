//! Integration tests for the protocol request pipeline.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use sdkwork_wechat_protocol::transport::{HttpRequest, HttpResponse, WechatTransport};
use sdkwork_wechat_protocol::{AppCredentials, Error, Query, Result, WechatApp, WechatConfig};
use serde_json::Value;

struct QueueTransport {
    requests: Mutex<Vec<HttpRequest>>,
    responses: Mutex<VecDeque<HttpResponse>>,
}

impl QueueTransport {
    fn new() -> Self {
        Self {
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(VecDeque::new()),
        }
    }

    fn push_json(&self, value: &Value) -> Result<()> {
        let body = serde_json::to_vec(value)?;
        self.push_response(200, body, "application/json");
        Ok(())
    }

    fn push_api_error(&self, errcode: i64, errmsg: &str) -> Result<()> {
        self.push_json(&serde_json::json!({ "errcode": errcode, "errmsg": errmsg }))
    }

    fn push_response(&self, status: u16, body: Vec<u8>, content_type: &str) {
        let response = HttpResponse {
            status,
            headers: vec![("Content-Type".to_string(), content_type.to_string())],
            body,
        };
        match self.responses.lock() {
            Ok(mut queue) => queue.push_back(response),
            Err(poisoned) => poisoned.into_inner().push_back(response),
        }
    }

    fn requests(&self) -> Vec<HttpRequest> {
        match self.requests.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn last_request(&self) -> Option<HttpRequest> {
        self.requests().last().cloned()
    }
}

#[async_trait]
impl WechatTransport for QueueTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse> {
        match self.requests.lock() {
            Ok(mut guard) => guard.push(request),
            Err(poisoned) => poisoned.into_inner().push(request),
        }
        let mut queue = match self.responses.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        queue
            .pop_front()
            .ok_or_else(|| Error::Transport("no queued response".to_string()))
    }
}

#[tokio::test]
async fn retries_once_after_token_invalid_error() -> Result<()> {
    let transport = Arc::new(QueueTransport::new());
    transport.push_json(&serde_json::json!({"access_token":"tok1","expires_in":7200}))?;
    transport.push_api_error(40001, "invalid credential")?;
    transport.push_json(&serde_json::json!({"access_token":"tok2","expires_in":7200}))?;
    transport.push_json(&serde_json::json!({"errcode":0,"errmsg":"ok","value":"done"}))?;
    let app = WechatApp::direct_with_transport(
        "wx_demo",
        "secret_demo",
        transport.clone(),
        "https://api.weixin.qq.com",
    );
    let value: Value = app.api().get("/cgi-bin/demo", Query::new()).await?;
    assert_eq!(value["value"], "done");
    let requests = transport.requests();
    assert_eq!(requests.len(), 4);
    assert!(requests[0].url.ends_with("/cgi-bin/stable_token"));
    assert!(requests[1].url.contains("access_token=tok1"));
    assert!(requests[2].url.ends_with("/cgi-bin/stable_token"));
    assert!(requests[3].url.contains("access_token=tok2"));
    Ok(())
}

#[tokio::test]
async fn no_token_get_does_not_append_access_token() -> Result<()> {
    let transport = Arc::new(QueueTransport::new());
    transport.push_json(&serde_json::json!({"openid":"o1","session_key":"sk"}))?;
    let app = WechatApp::with_static_token(
        AppCredentials::direct("wx_demo", "secret_demo"),
        "token_demo",
        transport.clone(),
        WechatConfig::default(),
    );
    let _: Value = app
        .api()
        .get_no_token("/sns/jscode2session", Query::new().push("appid", "wx_demo"))
        .await?;
    let request = transport
        .last_request()
        .ok_or_else(|| Error::InvalidResponse("missing request".to_string()))?;
    assert!(!request.url.contains("access_token"));
    Ok(())
}

#[tokio::test]
async fn query_values_are_percent_encoded() -> Result<()> {
    let transport = Arc::new(QueueTransport::new());
    transport.push_json(&serde_json::json!({"errcode":0}))?;
    let app = WechatApp::with_static_token(
        AppCredentials::direct("wx_demo", "secret_demo"),
        "token_demo",
        transport.clone(),
        WechatConfig::default(),
    );
    let _: Value = app
        .api()
        .get(
            "/cgi-bin/demo",
            Query::new().push("redirect_uri", "https://example.com/a b?x=1&y=2"),
        )
        .await?;
    let request = transport
        .last_request()
        .ok_or_else(|| Error::InvalidResponse("missing request".to_string()))?;
    assert!(
        request
            .url
            .contains("redirect_uri=https%3A%2F%2Fexample.com%2Fa+b%3Fx%3D1%26y%3D2")
    );
    Ok(())
}

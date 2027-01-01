# sdkwork-wechat-miniprogram

WeChat Mini Program server API client (direct enterprise and service-provider modes).

## Public API

`MiniProgramClient` exposes typed modules:

- `auth`: `code2_session` (auto direct/component endpoint), `check_session`, `reset_session_key`, `access_token`.
- `user`: phone number, encrypt keys, plugin open pid.
- `qrcode`: WXA code, unlimited code, QR code, URL Scheme, URL Link, short link, NFC scheme.
- `message`: subscribe message send and template management.
- `customer_service`, `security`, `media`, `analysis`, `operations`, `live`.
- `api()` returns the shared `WechatApi` for any catalog endpoint.

## Usage

```rust
use sdkwork_wechat_miniprogram::MiniProgramClient;
use sdkwork_wechat_protocol::WechatApp;

let app = WechatApp::direct("wx_appid", "app_secret")?;
let client = MiniProgramClient::new(app);
// let session = client.auth().code2_session("wx.login code").await?;
let _ = client;
# Ok::<(), sdkwork_wechat_protocol::Error>(())
```

For service-provider mode, build `WechatApp::component(...)` from `sdkwork-wechat-open-platform`; no business call changes.

## Test

`cargo test -p sdkwork-wechat-miniprogram`

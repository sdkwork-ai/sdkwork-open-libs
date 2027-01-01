# sdkwork-wechat

Facade crate re-exporting the SDKWork WeChat client modules.

## Public API

- Modules: `protocol`, `open_platform`, `miniprogram`, `official_account`, `payment`, `channels`.
- Re-exports: `WechatApp`, `WechatConfig`, `AppCredentials`, `Query`, `Result`, domain clients, and payment credentials.

## Usage

```rust
use sdkwork_wechat::{MiniProgramClient, WechatApp};

let app = WechatApp::direct("wx_appid", "app_secret")?;
let client = MiniProgramClient::new(app);
let _ = client;
# Ok::<(), sdkwork_wechat::Error>(())
```

## Test

`cargo test -p sdkwork-wechat`

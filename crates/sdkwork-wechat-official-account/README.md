# sdkwork-wechat-official-account

Official account (subscription and service account) server API client.

## Public API

`OfficialAccountClient::new(app, OfficialAccountKind::Subscription | Service)` exposes:

- `menu`, `message` (custom service, template, subscription, mass), `material`, `draft`, `publish`, `comment`.
- `user` (followers, tags, blacklist, openid change), `qrcode`, `analysis`, `oauth`, `jssdk`, `kf`.
- `callback::OfficialAccountCallback` for signature verification, AES-CBC decrypt/encrypt, inbound message parsing.
- `article::Article` shared article model.

## Usage

```rust
use sdkwork_wechat_official_account::{OfficialAccountClient, OfficialAccountKind};
use sdkwork_wechat_protocol::WechatApp;

let app = WechatApp::direct("appid", "app_secret")?;
let client = OfficialAccountClient::new(app, OfficialAccountKind::Service);
// let ticket = client.jssdk().get_ticket().await?;
let _ = client;
# Ok::<(), sdkwork_wechat_protocol::Error>(())
```

Service-provider mode is selected by `WechatApp::component` credentials; `oauth` automatically uses `/sns/oauth2/component/...` endpoints.

## Test

`cargo test -p sdkwork-wechat-official-account`

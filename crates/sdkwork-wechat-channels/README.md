# sdkwork-wechat-channels

WeChat Video Channels (视频号) API client.

## Public API

- `live`: live records, notices, Finder attributes, live data/leads, live dashboard.
- `leads`: leads info, request ids, component promote record/ids.
- `compass`: commerce overview, sold product data/list, buyer profile.
- `window`: window product add/get/list/off.
- `local_life`: local-life group-buy products, voucher code upload/consume/revoke/query, orders, funds flows, bills, after-sale.

Complex request/response payloads use `serde_json::Value` where the official schema is large; paths, names, and arguments are still strongly named.

## Usage

```rust
use sdkwork_wechat_channels::ChannelsClient;
use sdkwork_wechat_protocol::WechatApp;

let app = WechatApp::direct("wx_appid", "app_secret")?;
let client = ChannelsClient::new(app);
// let records = client.live().get_finder_live_record_list().await?;
let _ = client;
# Ok::<(), sdkwork_wechat_protocol::Error>(())
```

## Test

`cargo test -p sdkwork-wechat-channels`

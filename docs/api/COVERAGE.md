# WeChat Open API Coverage Matrix

> This file covers WeChat only. Non-WeChat platforms are covered in [OPEN_PLATFORM_COVERAGE.md](OPEN_PLATFORM_COVERAGE.md), and the full platform matrix is in [../platforms/README.md](../platforms/README.md).

## Official Catalog (machine-readable)

`sdkwork-wechat-protocol::catalog::ENDPOINTS` is generated from the official documentation indexes and contains:

| Platform | Endpoints |
| --- | --- |
| Mini program (`Platform::MiniProgram`) | 434 |
| Service account (`Platform::OfficialAccountService`) | 209 |
| Subscription account (`Platform::OfficialAccountSubscription`) | 135 |
| Video channels (`Platform::VideoChannels`) | 49 |
| Open Platform / service provider (`Platform::OpenPlatform`) | 252 |
| **Total** | **1079** |

Each entry records platform, module, Chinese interface name, request path, official doc path, and a bounded description. Any catalog endpoint can be invoked with:

```rust
use sdkwork_wechat_protocol::{HttpMethod, Query, WechatApp};
use serde_json::Value;

async fn call_any(app: &WechatApp) -> sdkwork_wechat_protocol::Result<Value> {
    app.api().request_json(
        HttpMethod::Post,
        "/wxa/business/performance/boot",
        Query::new(),
        Some(&serde_json::json!({})),
    ).await
}
```

## Typed Wrappers

### Mini program (`sdkwork-wechat-miniprogram`)

| Module | Typed methods |
| --- | --- |
| `auth` | `code2_session` (direct + component paths), `check_session`, `reset_session_key`, `access_token` |
| `user` | `get_phone_number`, `get_user_encrypt_key`, `get_plugin_open_pid` |
| `qrcode` | `get_wxa_code`, `get_wxa_code_unlimited`, `create_qr_code`, `generate_scheme`, `query_scheme`, `generate_url_link`, `query_url_link`, `generate_short_link`, `generate_nfc_scheme` |
| `message` | `send_subscribe_message`, `get_templates`, `get_categories`, `get_pub_template_titles`, `get_pub_template_keywords`, `add_template`, `delete_template` |
| `customer_service` | text/image/miniprogram/link/raw send, `typing`, kf account add/delete/list/online |
| `security` | `msg_sec_check`, `media_check_async`, `get_user_risk_rank` |
| `media` | `upload_temp_media`, `get_temp_media`, `upload_image_for_article` |
| `analysis` | daily/weekly/monthly retain, visit trend, summary, distribution, visit page, portrait, performance |
| `operations` | commit, page list, trial QR, submit/query/latest/undo audit, release, revert, gray release, version/dev info, visit status |
| `live` | create/list/delete room, import/push/update/delete goods, warehouse/approved goods |

Niche mini program modules (logistics, hardware, cloud development, short drama, virtual payment, etc.) are available via the catalog and `client.api().request_json`.

### Official account (`sdkwork-wechat-official-account`)

| Module | Typed methods |
| --- | --- |
| `menu` | create/get/delete/self-menu, conditional menu add/delete/try-match |
| `message` | custom service (text/image/voice/video/music/news/mpnews/miniprogram/raw/typing), template industry/list/add/delete/send, one-time subscription notification, biz subscribe send, auto-reply, mass send/preview/delete/status/speed |
| `material` | temp upload/get, HD voice, permanent add/get JSON/binary/delete/count/batch list, article image upload, uploadnews |
| `draft` | add/get/delete/update/count/batchget/switch |
| `publish` | submit/get/delete/getarticle/batchget |
| `comment` | open/close/list/elect/unmark/delete/reply add/delete |
| `user` | follower info/batch/info list, remark, tags CRUD, tag members, batch tag/untag, tag ids, blacklist, openid change |
| `qrcode` | create (typed scene helpers), show image, shorten gen/fetch |
| `analysis` | user summary/cumulate and all article/message/interface datacube endpoints |
| `oauth` | authorize URL, code exchange, refresh token, user info, auth check (direct + component paths) |
| `jssdk` | ticket fetch, config/signature helper |
| `kf` | account add/update/delete/invite/head image/list/online, sessions, waiting list, chat records |
| `callback` | plain/encrypted signature verification, AES decrypt, reply encryption, inbound message parse |

Service-only features are documented by `OfficialAccountKind::{Subscription, Service}` capability helpers; typed methods remain available and WeChat enforces account permissions.

### Video channels (`sdkwork-wechat-channels`)

All 39 non-basic video-channel endpoints are covered by named methods:

- `live`: live record list, notice list, Finder attributes, live data, leads data, dashboard list/data.
- `leads`: info by request/component id, request id list, component promote record, component id list.
- `compass`: overall, product data/list, buyer profile.
- `window`: add/get/list/off window products (typed requests).
- `local_life`: product add/list/cancel-audit/list/get/audit-free update/update/delist/delete, voucher code upload, stock update, order get, voucher get/list/consume/revoke, funds flow, voucher bill, after-sale get.

The 10 basic token/quota/IP endpoints are served by `sdkwork-wechat-protocol` (token provider) and the catalog.

### Payment (`sdkwork-wechat-payment`)

| Capability | Direct (`PaymentClient`) | Service provider (`PartnerPaymentClient`) |
| --- | --- | --- |
| JSAPI / mini program order | yes | yes (`sub_mchid`, `sub_appid`, payer) |
| Native order | yes | yes |
| APP order | yes | yes |
| H5 order | yes | yes |
| Query by out_trade_no / transaction_id | yes | yes |
| Close order | yes | yes |
| Refund / query refund | yes | yes |
| JSAPI/APP invocation parameters | yes | JSAPI with invoking app id |
| Profit sharing request/return/unfreeze/query/bill/receivers | — | yes |
| Notification verify + AES-GCM decrypt | yes | yes |
| Generic signed APIv3 call | `call_json` | `call_json` |
| APIv2 XML | `V2PaymentClient` unified order/query/close/refund/refund query/notify | partner fields via `V2Credentials::partner` |

Not yet typed (available through `call_json` for APIv3 and `V2PaymentClient` for base v2): transfers, red packets, merchant coupons, payment score, combined orders, and other specialized payment services.
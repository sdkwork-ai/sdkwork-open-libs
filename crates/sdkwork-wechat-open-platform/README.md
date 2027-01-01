# sdkwork-wechat-open-platform

WeChat Open Platform third-party (component) service-provider client.

## Public API

- `OpenPlatformClient::component_access_token`, `start_push_ticket`, `create_pre_auth_code`, `query_auth`.
- `get_authorizer_info`, `get_authorizer_list`, `get_authorizer_option`, `set_authorizer_option`.
- `authorizer_token_provider`, `authorizer_app`, `authorizer_app_from_auth` to build a mode-independent `WechatApp` for an authorizer.
- `ComponentTokenProvider` requires `component_appid`, `component_appsecret`, and the latest `component_verify_ticket`.
- `AuthorizerTokenProvider` refreshes `authorizer_access_token` and persists rotated refresh tokens in process.
- `ComponentCallbackCrypto` verifies/decrypts ticket push callbacks.

## Usage

Implement `ComponentVerifyTicketProvider` to persist the ticket pushed by WeChat, then:

```rust
use sdkwork_wechat_open_platform::{MemoryVerifyTicketProvider, OpenPlatformClient};
use std::sync::Arc;

let tickets = Arc::new(MemoryVerifyTicketProvider::new("ticket_from_callback"));
let client = OpenPlatformClient::with_reqwest("wx_component", "component_secret", tickets)?;
let pre_auth = client.create_pre_auth_code(); // async call in real code
let _ = pre_auth;
# Ok::<(), sdkwork_wechat_protocol::Error>(())
```

## Test

`cargo test -p sdkwork-wechat-open-platform`

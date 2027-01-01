# sdkwork-wechat-protocol

Shared protocol primitives for every SDKWork WeChat client crate.

## Public API

- `WechatTransport`, `HttpRequest`, `HttpResponse`, `HttpMethod`, default `ReqwestTransport` (feature `reqwest-transport`, enabled by default).
- `WechatApi`: authenticated/unauthenticated JSON and binary requests, single retry on token-invalid errors.
- `WechatApp` and `AppCredentials::Direct` / `Component`: mode-independent application handle.
- `AccessTokenProvider`, `ClientCredentialTokenProvider`, `StaticTokenProvider`, `TokenConfig`, `TokenMode`.
- `crypto`: callback SHA-1 signatures, `MessageCrypto` AES-CBC callbacks, mini program data decryption.
- `xml`: flat XML build/parse for callbacks and APIv2 envelopes.
- `catalog`: 1079 official endpoint entries across mini program, service account, subscription account, video channels, and Open Platform.
- `test_support::MockTransport` behind the non-default `test-support` feature.

## Configuration

```rust
use sdkwork_wechat_protocol::{WechatApp, WechatConfig};

let config = WechatConfig::default()
    .with_timeout(std::time::Duration::from_secs(20))
    .with_token_refresh_lead(std::time::Duration::from_secs(600));
let app = WechatApp::direct("wx_appid", "app_secret")?;
let _ = (app, config);
# Ok::<(), sdkwork_wechat_protocol::Error>(())
```

## Test

`cargo test -p sdkwork-wechat-protocol`

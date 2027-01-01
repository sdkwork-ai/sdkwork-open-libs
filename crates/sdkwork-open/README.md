# sdkwork-open

Umbrella facade for every SDKWork open-platform client.

## Modules

`core`, `payment`, `alipay`, `weibo`, `x`, `meta`, `google`, `apple`, `wechat`.

## Usage

```rust
use sdkwork_open::{alipay::AlipayCredentials, core::Query};

let _ = AlipayCredentials::new("app", "key");
assert!(Query::new().is_empty());
```

## Test

`cargo test -p sdkwork-open`

# sdkwork-wechat-payment

WeChat Pay client: APIv3 direct/service-provider and APIv2 XML.

## Public API

- `PaymentClient`: direct merchant JSAPI/Native/APP/H5 orders, query, close, refund, refund query, JSAPI/APP pay params, notification verify/decrypt, generic signed `call_json`.
- `PartnerPaymentClient`: service-provider JSAPI/Native/APP/H5 orders with `sub_mchid`, query/close/refund, profit sharing and receivers, notifications, generic `call_json`.
- `PaymentCredentials`: merchant id, serial, private key PEM, APIv3 key, optional platform public key, base URL.
- `MerchantSigner`, `PlatformVerifier`: RSA-SHA256 authorization headers and verification.
- `verify_and_decrypt_notification`: APIv3 notification verification + AES-256-GCM decryption.
- `v2::V2PaymentClient`: unified order, order query, close order, refund, refund query, notification signature verification (MD5/HMAC-SHA256).

## Usage

```rust
use sdkwork_wechat_payment::{PaymentClient, PaymentCredentials};

let credentials = PaymentCredentials::new("1900000109", "SERIAL", "-----BEGIN PRIVATE KEY-----\n...\n-----END PRIVATE KEY-----", "0123456789abcdef0123456789abcdef")
    .with_platform_public_key("-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----");
let client = PaymentClient::with_reqwest(&credentials, "wx_appid")?;
let _ = client;
# Ok::<(), sdkwork_wechat_payment::Error>(())
```

Production notes: configure the WeChat Pay platform public key to verify responses and notifications; APIv2 refunds require a client certificate in the transport.

## Test

`cargo test -p sdkwork-wechat-payment`

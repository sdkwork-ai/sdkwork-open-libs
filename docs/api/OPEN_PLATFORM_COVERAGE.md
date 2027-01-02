# Non-WeChat Open Platform Coverage

WeChat coverage lives in [COVERAGE.md](COVERAGE.md). This file covers the v0.2.0 platform additions.

Consumer migration and capability ownership are recorded in
[MIGRATION_STATUS.md](MIGRATION_STATUS.md).

## Cloud push capability and adapters

| Crate | Provider / protocol | Typed surface | Verification |
| --- | --- | --- | --- |
| `sdkwork-open-push` | Provider-neutral registry and contracts | `PushProvider`, `PushSendRequest`, `PushNotification`, `PushDeliveryResult`, `provider_registry`, `provider_supports`, `providers_for_device` | registry coverage tests |
| `sdkwork-open-apple` | APNs HTTP/2 token auth | `ApnsClient`, `ApnsClientConfig` | mock transport send + 410 invalid-token tests |
| `sdkwork-open-google` | FCM HTTP v1 | `FcmClient::from_service_account`, service-account token provider | mock transport send + 404 invalid-token tests |
| `sdkwork-open-huawei` | Huawei Push Kit v1 OAuth | `HmsClient`, `HmsCredentials` | token cache, refresh, payload tests |
| `sdkwork-open-honor` | Honor Push Kit v1 OAuth | `HonorClient`, `HonorCredentials` | mock transport send test |
| `sdkwork-open-xiaomi` | MiPush v3 regid form API | `XiaomiClient` | form encoding + `Authorization: key=` test |
| `sdkwork-open-oppo` | OPPO Push v1 auth + unicast | `OppoClient`, `OppoCredentials` | SHA-256 auth + form message test |
| `sdkwork-open-vivo` | vivo Push auth + single send | `VivoClient`, `VivoCredentials` | MD5 auth + send test |
| `sdkwork-open-meizu` | Meizu signed form pushByPushId | `MeizuClient`, `MeizuCredentials` | MD5 sorted-param sign + form test |
| `sdkwork-open-webpush` | RFC 8030/8291/8292 (VAPID, aes128gcm) | `WebPushClient`, `encrypt_web_push_payload`, `decrypt_web_push_payload` | encrypt/decrypt round-trip + VAPID request test |
| `sdkwork-open-wns` | Windows WNS OAuth + toast XML | `WnsClient`, `WnsCredentials` | channel host validation + toast send test |
| `sdkwork-open-aws` | Amazon SNS `Publish` JSON message | `SnsClient` | SigV4 + form publish test |
| `sdkwork-open-aliyun` | Alibaba Cloud Mobile Push RPC | `AliyunPushClient` | signed RPC `Push` test |

Known gaps: provider delivery-receipt webhook signature verification is not yet implemented here (client receipts are consumed by the messaging service); batch send APIs are exposed through the single-recipient `PushProvider` contract and fanned out by the consumer.

## sdkwork-open-core

- HTTP transport trait + reqwest implementation, error model, token provider traits, static provider, query/multipart, PKCE, `generate_nonce`, mock transport.

## sdkwork-open-alipay

| Area | Typed API |
| --- | --- |
| Gateway | `execute`, `execute_params`, `execute_typed` for every Alipay method; RSA2 request signing |
| OAuth | `user_authorize_url`, `app_auth_url`, `exchange_oauth_code`, `refresh_oauth_token`, `user_info`, `exchange_app_auth_code` |
| Trade | `trade_create`, `trade_precreate`, `trade_query`, `trade_refund`, `trade_close`, `trade_page_pay_url`, `trade_wap_pay_url`, `trade_app_pay_string` |
| Notify | `verify_notify`, `parse_notify` (excludes `sign`/`sign_type`) |
| Common payment | `PaymentProvider` implementation (QrCode, WebRedirect, H5, MobileApp, MiniProgram, query, refund, notify) |

All other Alipay methods are available through the signed gateway escape hatch.

## sdkwork-open-weibo

- OAuth: authorize URL, code exchange, refresh, revoke.
- Typed: `verify_credentials`, timelines, status CRUD, `comments_for_status`, `create_comment`, `delete_comment`, `reply_comment`, `delete_reply_comment`, `friends`, `followers`, `follow`, `unfollow`, `favorites`, `favorite`, `unfavorite`, `shorten_url`, `expand_url`, `rate_limit_status`.
- Generic: `get_json`, `post_form_json`.
- No ISV mode; token provider per user.

## sdkwork-open-x

- OAuth2 PKCE: authorization URL, code exchange, refresh, revoke.
- App-only Bearer and user token provider.
- Typed: create/delete/get tweet, recent search, user lookup by username/id, me, user tweets, followers/following, follow/unfollow, likes/unlikes, liked tweets, bookmarks/remove-bookmark/bookmark list.
- OAuth 1.0a request signing + multipart media upload client.
- Generic: `get_json`, `post_json`, `delete_json`.

## sdkwork-open-meta

- Facebook Login authorize URL, code exchange, long-lived token exchange, debug_token.
- Graph: `me`, `object`, page post publish/list, generic get/post/delete; appsecret_proof automatic.
- Instagram: media list, container create, publish.
- WhatsApp Cloud API: send text, send template.
- Webhook: HMAC-SHA256 signature verification, challenge verification, and typed `parse_webhook` / `parse_verified_webhook`.

## sdkwork-open-google

- OAuth2 authorize URL (optional PKCE), code exchange, refresh, revoke, OIDC userinfo, and OIDC ID token verification with Google JWKS (`GoogleIdTokenVerifier`).
- Service-account RS256 JWT, token provider with cache, generic authenticated REST client with API key support.
- Google Pay `PaymentData` parser; gateway token extraction; `DIRECT` token classification.

## sdkwork-open-apple

- ES256 JWT signer and unverified payload decoder (for diagnostics/external verification).
- Sign in with Apple ID token verification with Apple JWKS (`AppleIdTokenVerifier`, `verify_apple_id_token`).
- Sign in with Apple client secret, authorize URL, token exchange/refresh/revoke.
- App Store Server API: transaction info, subscription statuses, transaction history.
- Apple Pay merchant session request and payment token envelope parser.

## sdkwork-open-payment

- `Money`/`Currency` exact decimal parsing and formatting.
- Normalized status/scene/request/result types.
- `PaymentProvider` trait; implemented by `sdkwork-wechat-payment::PaymentClient` and `sdkwork-open-alipay::AlipayClient`.
# Platform Matrix

This repository unifies multiple open-platform clients under one Rust workspace. Each platform
crate is independently consumable; only the facade crates compose platforms.

Consumer migration and capability ownership are recorded in
[../api/MIGRATION_STATUS.md](../api/MIGRATION_STATUS.md).

| Platform | Crate | Auth / integration modes | Signing / transport highlights |
| --- | --- | --- | --- |
| WeChat (mini program, official account, channels) | `sdkwork-wechat-*` | Direct (`appid`+`secret`) and service provider (`component`/`authorizer` token) | `stable_token`, component tickets, AES-CBC callbacks, 1079-endpoint catalog |
| WeChat Pay | `sdkwork-wechat-payment` | Direct merchant and partner (`sp_mchid`+`sub_mchid`) | APIv3 RSA-SHA256 auth, AES-GCM notify decrypt, APIv2 MD5/HMAC XML |
| Alipay | `sdkwork-open-alipay` | Direct and ISV (`app_auth_token`) | RSA2 gateway signature, sync response/notify verification, trade payment |
| Weibo | `sdkwork-open-weibo` | OAuth2 user token (no ISV) | form OAuth, access-token query, v2 error envelopes |
| X | `sdkwork-open-x` | OAuth2 PKCE user token or app-only Bearer | Bearer auth, v2 envelope/error mapping |
| Meta | `sdkwork-open-meta` | Facebook Login / page / system-user token via provider | `appsecret_proof`, `X-Hub-Signature-256` webhook verification |
| Google | `sdkwork-open-google` | OAuth2 user, API key, or service account | RS256 JWT service-account flow, OIDC userinfo, Google Pay parsing |
| Apple | `sdkwork-open-apple` | Team/key `.p8` ES256; Apple Pay merchant identity mTLS | Sign in with Apple JWT, App Store Server API, Apple Pay session/token |
| Payment abstraction | `sdkwork-open-payment` | Provider-neutral | Integer minor-unit money, `PaymentProvider` trait |

## Alignment Notes

- OAuth2 flows use PKCE S256 where the platform supports it (X, Google optional).
- Amounts are never floats; each provider converts exact decimal strings or integer minor units.
- Webhooks are verified before being trusted/decrypted.
- Wallet integrations stay honest about PSP boundaries: Google Pay `DIRECT` ECv2 decryption and
  Apple Pay token decryption require merchant/PSP cryptographic infrastructure and are not
  reimplemented with unverified shortcuts.

## Known Gaps (tracked for future iterations)

- WeChat: niche official catalog endpoints are callable through the generic executor, not all have typed DTOs.
- WeChat Pay: transfer/red-packet/coupon/payment-score services are reachable through the signed `call_json` escape hatch.
- Alipay: `execute` covers every gateway method; typed coverage focuses on OAuth, trade payments (including trade.create), and notify verification.
- Weibo: OAuth1.0a is not implemented; OAuth2 token flows, comments, friendships, favorites, short URL, and rate-limit endpoints are.
- X: OAuth 1.0a signing and multipart media upload are implemented; OAuth2 PKCE and app-only Bearer are implemented.
- Google Pay: `DIRECT` ECv2 verification/decryption is intentionally left to Tink/PSP integration; Google OIDC ID token verification is implemented.
- Apple Pay: payment token decryption is PSP/acquirer-side; Sign in with Apple ID token JWKS verification is implemented; App Store Server Notifications JWS chain verification is not yet implemented.

## v0.2.0 Alignment Increment

- Alipay: `trade.create`, MiniProgram common-payment scene.
- Weibo: comments, friendships/followers, favorites, short URL, rate-limit status.
- X: likes/bookmarks endpoints, OAuth 1.0a request signing, media upload.
- Meta: typed webhook parsing and verified webhook parsing.
- Google: OIDC ID token RS256/JWKS verification.
- Apple: Sign in with Apple ID token RS256/JWKS verification.

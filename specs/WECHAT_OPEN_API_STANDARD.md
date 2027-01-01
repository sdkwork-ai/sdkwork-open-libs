# WeChat Open API Library Standard

Status: stable  
Scope: WeChat crates in the `sdkwork-open-libs` Rust workspace  
Authority: narrows `RUST_CODE_SPEC.md`, `NAMING_SPEC.md`, `SECURITY_SPEC.md`, and `TEST_SPEC.md` for this repository.

## 1. Crate Boundaries

- `sdkwork-wechat-protocol` owns transport, errors, token providers, credentials, crypto, XML, and the endpoint catalog.
- Domain crates `sdkwork-wechat-miniprogram`, `sdkwork-wechat-official-account`, `sdkwork-wechat-payment`, and `sdkwork-wechat-channels` depend only on `sdkwork-wechat-protocol` (plus third-party crates).
- `sdkwork-wechat-open-platform` depends only on `sdkwork-wechat-protocol` and provides service-provider token providers.
- `sdkwork-wechat` is a facade; it must not contain business logic.
- A domain crate MUST NOT depend on another domain crate.

## 2. Integration Modes

- Business APIs MUST accept `WechatApp` (or `WechatApi`) and MUST NOT branch on direct vs component mode.
- Mode branches are allowed only in authentication endpoints whose wire paths differ (`/sns/jscode2session` vs `/sns/component/jscode2session`, `/sns/oauth2/...` vs `/sns/oauth2/component/...`).
- `AppCredentials::Direct` carries `app_id + app_secret`; `AppCredentials::Component` carries authorizer `app_id`, `component_app_id`, and a component token provider.
- A component-mode app MUST supply an `authorizer_access_token` provider to `WechatApp`; a direct app MUST NOT require a component token.

## 3. Tokens

- Direct token acquisition defaults to `POST /cgi-bin/stable_token`; `GET /cgi-bin/token` is opt-in via `TokenMode::Classic`.
- Token providers MUST cache at most the current token, refresh before expiry, and coalesce concurrent refreshes.
- `WechatApi` MUST retry an authenticated request at most once when WeChat returns 40001, 40014, or 42001, after invalidating the rejected token.
- Component tokens MUST include the latest `component_verify_ticket`; a missing ticket is a token error, not an empty request field.
- Authorizer token refresh MUST persist any rotated `authorizer_refresh_token` returned by WeChat.

## 4. Errors And Responses

- HTTP 200 with non-zero `errcode` is an API error; HTTP status alone is never the success verdict.
- Binary endpoints MUST parse JSON error envelopes instead of returning them as file bytes.
- Error messages and `Debug` output MUST NOT contain app secrets, access tokens, refresh tokens, API keys, or private keys.
- Library code MUST NOT panic, unwrap, or expect on external input.

## 5. Cryptography

- Callback signatures are SHA-1 over sorted `[token, timestamp, nonce]` or `[token, timestamp, nonce, encrypt]` parts.
- Encrypted callback payloads are AES-256-CBC with PKCS#7 padding, IV = first 16 bytes of the decoded `EncodingAESKey`; decrypted messages MUST validate the trailing app id.
- APIv3 signatures use RSA-SHA256 over `method\nurl\ntimestamp\nnonce\nbody\n`; APIv3 notification resources use AES-256-GCM with the APIv3 key, 12-byte nonce, and associated data.
- APIv2 signatures sort non-empty fields excluding `sign`, append `&key=<api_key>`, and use MD5 or HMAC-SHA256 per configuration.
- Signature verification MUST happen before trusting or decrypting payloads.

## 6. Catalog And Coverage

- `sdkwork-wechat-protocol::catalog::ENDPOINTS` is generated from official WeChat documentation indexes and MUST contain every indexed endpoint for the five platforms (mini program, service account, subscription account, video channels, Open Platform).
- New endpoints MUST be added to the catalog in the same change; typed wrappers MUST have a mock-transport test.
- A catalog endpoint without a typed wrapper MUST remain callable via `WechatApi::request_json` (or `PaymentClient::call_json` for APIv3).
- Coverage gaps MUST be recorded in `docs/api/COVERAGE.md`.

## 7. Payment

- Direct and partner clients MUST share signing, transport, and notification code through one internal core.
- Partner requests MUST inject `sp_mchid`/`sp_appid` from client credentials and require `sub_mchid` per request.
- APIv3 response signature verification MUST run when a platform public key is configured; notification verification MUST fail without one.
- APIv3 key length MUST be validated as exactly 32 bytes before AES-GCM use.
- APIv2 refund requires a client certificate in production; the library must document this boundary and not pretend a plain transport is sufficient.

## 8. Testing

- Tests MUST NOT perform network calls; use `WechatTransport` fakes or `test-support::MockTransport`.
- Tests MUST cover direct and component login paths, component token ticket usage, authorizer refresh rotation, callback crypto, payment signing/verification/decryption, and one generic catalog call per domain.
- `cargo fmt --all --check`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings` MUST pass before completion.

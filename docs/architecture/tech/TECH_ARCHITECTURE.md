# SDKWork WeChat Open API Library Technical Architecture

Status: active  
Owner: SDKWork maintainers  
Specs: RUST_CODE_SPEC.md, NAMING_SPEC.md, MODULE_SPEC.md, SECURITY_SPEC.md, ARCHITECTURE_DECISION_SPEC.md  

## 1. Architecture Overview

本仓库是一个多 crate Rust 工作区，所有业务客户端共享一个协议层 crate。业务域 crate 只依赖 `sdkwork-wechat-protocol`；域之间没有依赖，`sdkwork-wechat` 仅做门面重导出。

```text
                    sdkwork-wechat (facade)
                  /       |       |       \
   sdkwork-wechat-   sdkwork-wechat-   sdkwork-wechat-   sdkwork-wechat-
   miniprogram       official-account  channels          payment
                  \       |       /               /
                 sdkwork-wechat-open-platform (service provider)
                              |
                     sdkwork-wechat-protocol
             (transport, token, errors, crypto, catalog, app)
```

High cohesion / low coupling:

- **Protocol** owns cross-cutting concerns and has no domain knowledge.
- **Open Platform** implements component/authorizer token providers, which implement protocol traits.
- **Domain clients** accept `WechatApp` and never branch on business APIs for the integration mode.
- **Payment** has its own HTTP signing core because WeChat Pay uses RSA APIv3 headers rather than `access_token`, but reuses the transport trait.

## 2. Technology Choices

| Concern | Choice | Rationale |
| --- | --- | --- |
| HTTP transport | `WechatTransport` trait + reqwest 0.13 rustls feature | Testable, no OpenSSL dependency |
| Token storage | `AccessTokenProvider` trait, default `Mutex<Option<CachedToken>>` | Caller-controlled persistence; single-flight refresh |
| Serialization | serde / serde_json | Typed DTOs and generic escape hatch |
| Crypto | sha1, sha2, hmac, aes, cbc, aes-gcm, rsa | Callback AES-CBC, APIv2 MD5/HMAC, APIv3 RSA/AES-GCM |
| XML | small flat-XML helper | WeChat callback and APIv2 envelopes are flat |
| Errors | thiserror typed enums | Matchable error kinds; no panics in library code |
| Endpoint catalog | generated Rust static table | Full official index, zero runtime IO |

## 3. System Boundaries And Modules

### 3.1 Mode-independent app handle

`WechatApp` = `AppCredentials` + `WechatApi` (transport + base URL + token provider).

- `AppCredentials::Direct { app_id, app_secret }`
- `AppCredentials::Component { app_id, component_app_id, component_token_provider }`

Business APIs only use `WechatApi` and its token provider. Login (`jscode2session`) and web OAuth inspect credentials because WeChat exposes distinct `/sns/component/...` endpoints.

### 3.2 Token lifecycle

- `ClientCredentialTokenProvider` calls `/cgi-bin/stable_token` (default) or `/cgi-bin/token`; caches one token and refreshes `refresh_lead` before expiry.
- `ComponentTokenProvider` requires a `component_verify_ticket` from `ComponentVerifyTicketProvider` and calls `/cgi-bin/component/api_component_token`.
- `AuthorizerTokenProvider` exchanges the long-lived refresh token at `/cgi-bin/component/api_authorizer_token`, rotates the refresh token, and supplies `authorizer_access_token` to `WechatApp`.
- `WechatApi` retries once on error codes 40001/40014/42001 after invalidating the token.

### 3.3 Payment

`PaymentCore` signs APIv3 requests (`WECHATPAY2-SHA256-RSA2048`), serializes JSON, parses `{code,message}` errors, and optionally verifies response signatures with a platform public key. `PaymentClient` (direct) and `PartnerPaymentClient` (service provider) share the core. Notifications are verified from `Wechatpay-Timestamp/Nonce/Signature` headers and decrypted with AES-256-GCM using the APIv3 key. `V2PaymentClient` handles legacy XML, MD5/HMAC-SHA256 signing, and signed notifications.

### 3.4 Unified OAuth registry

`sdkwork-open::oauth` owns the third-party login provider registry: provider code, protocol family, authorization/token/userinfo/JWKS endpoints, default scopes, client-id parameter, request/identity styles, and PKCE capability. It provides authorization-code exchange, normalized token/claims results, WeChat mini-program login/phone exchange, and RS256 `id_token` verification. The module composes dedicated platform crates where they exist (Alipay signed gateway, Apple ES256 client secret) and a registry-driven generic path for the remaining providers. Consumers own persistence, policy, and claim mapping only; no consumer hard-codes provider endpoints or re-implements token exchange (see `../sdkwork-specs/OPEN_LIBS_SPEC.md`).

## 4. Directory And Package Layout

```text
crates/
  sdkwork-wechat-protocol/       # shared primitives, catalog
  sdkwork-wechat-open-platform/  # component + authorizer tokens, authorization APIs
  sdkwork-wechat-miniprogram/    # mini program APIs
  sdkwork-wechat-official-account/
  sdkwork-wechat-payment/        # APIv3 direct/partner + APIv2
  sdkwork-wechat-channels/       # video channel APIs
  sdkwork-wechat/                # facade
  sdkwork-open/                  # all-platform facade; src/oauth.rs is the unified OAuth registry/client
specs/
  component.spec.json
  WECHAT_OPEN_API_STANDARD.md
docs/
  product/prd/PRD.md
  architecture/tech/TECH_ARCHITECTURE.md
  api/COVERAGE.md
```

## 5. API, SDK, And Data Ownership

- No HTTP API authority or generated SDK; this is a client library.
- DTOs are owned by the domain crate that uses them; shared article/response types stay inside the official account crate.
- The endpoint catalog is the machine-readable coverage authority in `sdkwork-wechat-protocol::catalog`.
- No persistence or credentials are stored in the repository; tokens are held only in in-process bounded caches.

## 6. Security, Privacy, And Observability

- `Debug` implementations redact app secrets, tokens, API keys, and private key material.
- Error messages never include request URLs containing `secret` or `access_token`; HTTP errors truncate bodies to 512 characters.
- Callback signatures are verified before AES decryption; decrypted messages validate the trailing app id.
- Payment notifications require a configured platform public key; APIv3 resource decryption validates key and nonce lengths.
- The library does not install a logger, write to stdout/stderr, or open network connections during unit tests.
- Library calls accept an injected transport; the default reqwest transport has a configured timeout.

## 7. Deployment Profile And Runtime Topology

None. This is a library workspace embedded in host applications; it has no listener, process, or deployment surface.

## 8. Architecture Decision Index

- One protocol crate, five domain crates, one facade crate.
- Integration mode is represented by credentials + token provider rather than duplicated API crates.
- Service-provider OAuth/login endpoints are selected at auth boundary only.
- Complete endpoint catalog plus generic JSON escape hatch to keep coverage without hand-typing thousands of DTOs.
- Payment v3 direct and partner clients share a signed core; APIv2 lives in the same payment crate.

## 9. Verification

```bash
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
node ../sdkwork-specs/tools/check-rust-crate-naming-standard.mjs --root .
node ../sdkwork-specs/tools/audit-repository-baseline.mjs --root .
```
## 10. Multi-Platform Architecture (v0.2.0)

```text
                       sdkwork-open (facade)
        +-----------+-----------+-----------+-----------+-----------+
     sdkwork-    sdkwork-    sdkwork-    sdkwork-    sdkwork-    sdkwork-
     open-       open-       open-       open-       open-       wechat
     alipay      weibo       x           meta        google/apple  (group)
        |            |           |           |           |           |
        +------------+-----------+-----------+-----------+-----------+
                                  |
                         sdkwork-open-core
              (transport, errors, tokens, PKCE, query, multipart)
```

- Platform crates depend only on `sdkwork-open-core` (plus `sdkwork-open-payment` when they implement the common payment port).
- `sdkwork-open-alipay` and `sdkwork-wechat-payment` implement `PaymentProvider`; `sdkwork-open-payment` owns the shared models and trait.
- WeChat protocol crates re-export core error/transport/token/query types, so existing WeChat consumers remain source-compatible.
- Each platform owns its own signing scheme: WeChat AES/CBC callbacks and RSA APIv3; Alipay RSA2 gateway; X/Google/Apple OAuth/JWT; Meta HMAC webhook proofs.

### 10.1 Payment Alignment

- `Money` stores integer minor units per ISO 4217 currency (`JPY` zero-decimal, others two-decimal in the current enum).
- `Money::parse_decimal` performs exact decimal parsing without floats; providers format to their required decimal strings.
- `PaymentProvider` normalizes create/query/refund/notify across WeChat Pay and Alipay.
- Wallet boundaries are explicit: Google Pay `PAYMENT_GATEWAY` tokens are forwarded to the PSP; `DIRECT` ECv2 tokens require external Tink/PCI infrastructure. Apple Pay merchant validation needs an mTLS transport; payment token decryption remains PSP-side.

### 10.2 Migration Note

The repository root moved from `sdkwork-open-lib-wechat` to `sdkwork-open-libs`. crate names remain stable for WeChat (`sdkwork-wechat-*`) while new platforms use `sdkwork-open-*`.

# SDKWork Open Platform Library Standard

Status: stable  
Scope: multi-platform open API client workspace (`sdkwork-open-libs`)  
Authority: narrows `RUST_CODE_SPEC.md`, `NAMING_SPEC.md`, `SECURITY_SPEC.md`, and `TEST_SPEC.md` for this repository; the global consumer contract is `../sdkwork-specs/OPEN_LIBS_SPEC.md`.

## 1. Crate Boundaries

- `sdkwork-open-core` owns transport, errors, token provider traits, query/multipart, and PKCE.
- Platform crates (`sdkwork-open-alipay`, `sdkwork-open-weibo`, `sdkwork-open-x`, `sdkwork-open-meta`, `sdkwork-open-google`, `sdkwork-open-apple`) depend on `sdkwork-open-core` and MUST NOT depend on another platform crate.
- WeChat crates (`sdkwork-wechat-*`) depend on `sdkwork-wechat-protocol`, which re-exports core primitives; WeChat crates MUST NOT depend on non-WeChat platform crates.
- `sdkwork-open-payment` owns provider-neutral payment models and the `PaymentProvider` trait; platform payment adapters may depend on it.
- `sdkwork-wechat` and `sdkwork-open` are composition facades only; they MUST NOT contain business logic.

## 2. Authentication And Modes

- The unified OAuth provider registry and client live in `sdkwork-open::oauth` (`crates/sdkwork-open/src/oauth.rs`): provider metadata (codes, protocol families, endpoints, scopes, encodings, capabilities), authorization-code exchange, identity/userinfo resolution, WeChat mini-program login/phone, and OIDC `id_token` verification.
- Providers listed in that registry are the single source of truth for built-in endpoints/scopes. Consumers such as `sdkwork-iam` seed catalogs from it and may store only explicit endpoint overrides; they MUST NOT keep a competing endpoint table.
- Platform crates keep their provider-specific typed clients (`sdkwork-open-alipay`, `sdkwork-open-apple`, `sdkwork-open-google`, `sdkwork-wechat-*`); the facade OAuth module composes them and provides the generic registry-driven path for providers without a dedicated crate.
- New OAuth providers or capability changes MUST update the registry, the capability tests in `sdkwork-open::oauth`, and any coverage docs in one change.

- Platform clients MUST accept credentials/token providers so multi-tenant and delegated modes do not require business API branching.
- OAuth2 flows MUST use PKCE with S256 where the platform supports it and MUST avoid implicit-flow assumptions.
- Alipay ISV mode MUST send `app_auth_token` on every delegated request; direct mode MUST NOT require it.
- Weibo and X have no ISV mode; multi-tenant callers supply per-user token providers.
- Google service-account JWTs MUST use RS256 and be cached only until shortly before expiry.
- Apple client secrets and App Store Server API tokens MUST use ES256 with `kid` headers; private keys MUST NOT appear in Debug/error output.

## 3. Signing And Verification

- Alipay request signatures exclude `sign` and empty values and include `sign_type`; asynchronous notify verification excludes `sign` and `sign_type`.
- Meta Graph requests include `appsecret_proof`; webhooks verify `X-Hub-Signature-256` over the raw body.
- X and Google REST clients MUST attach credentials only through the configured transport headers.
- Google Pay `PAYMENT_GATEWAY` tokens MUST be forwarded unchanged to the PSP. `DIRECT` ECv2 tokens MUST NOT be treated as decrypted/verified without Google Tink/merchant-key infrastructure and PCI DSS scope.
- Apple Pay merchant validation MUST use an mTLS-capable `HttpTransport` in production; payment tokens remain encrypted for the PSP/acquirer.

## 4. Payment Domain Alignment

- Money MUST use integer minor units and never floating point on the wire or in domain models.
- `PaymentProvider` adapters MUST map provider states to `PaymentStatus` and preserve raw provider payloads when callers need provider fields.
- Provider adapters MUST validate currency support (WeChat Pay currently CNY only).
- Refund operations requiring original order amounts MUST return a typed invalid-input error when missing.

## 5. Testing And Verification

- Tests MUST NOT perform network calls; use `sdkwork-open-core::test_support::MockTransport`.
- Tests MUST cover OAuth URL construction, signed requests, provider error mapping, webhook verification, payment adapters, and WeChat regression paths.
- Required gates: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the sdkwork-specs repository validators.

## 6. Coverage Boundaries

- WeChat maintains a generated 1079-endpoint catalog in `sdkwork-wechat-protocol::catalog`.
- Non-WeChat platforms expose typed core APIs plus generic signed/REST escapes (`execute`, `get_json`, `post_json`, `delete_json`); known gaps MUST be recorded in `docs/platforms/README.md` and `docs/api/OPEN_PLATFORM_COVERAGE.md`.

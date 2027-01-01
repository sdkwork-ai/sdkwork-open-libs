# sdkwork-open-core

Shared cross-platform primitives for all SDKWork open-platform clients.

## Public API

- `HttpTransport`, `HttpRequest`, `HttpResponse`, `HttpMethod`, default `ReqwestTransport` (feature `reqwest-transport`).
- `Error`, `Result` (numeric WeChat-style and generic string provider errors, token-invalid classification).
- `AccessToken`, `AccessTokenProvider`, `StaticTokenProvider`, `DEFAULT_TOKEN_TTL_SECONDS`.
- `Query`, `MultipartForm`, `MultipartFile`.
- `PkcePair`, `generate_pkce`, `s256_challenge` (RFC 7636).
- `test_support::MockTransport` behind the non-default `test-support` feature.

## Test

`cargo test -p sdkwork-open-core`

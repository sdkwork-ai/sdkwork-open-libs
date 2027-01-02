# Consumer Migration and Capability Ownership

This page records which third-party open-platform protocols are owned by
`sdkwork-open-libs` and which consumer repositories delegate to them. It
complements [OPEN_PLATFORM_COVERAGE.md](OPEN_PLATFORM_COVERAGE.md) and
[the platform matrix](../platforms/README.md).

## Owned capability modules

| Area | Owned in `sdkwork-open-libs` | Main consumers |
| --- | --- | --- |
| OAuth/OIDC | `sdkwork-open::oauth` provider registry, authorization/token/userinfo exchange, PKCE, JWKS verification, `validate_id_token_claims`; `sdkwork-open-google`, `sdkwork-open-apple`, `sdkwork-open-github` | `sdkwork-iam`, GitHub integration provider |
| Payments | `sdkwork-open-alipay`, `sdkwork-wechat-protocol`, `sdkwork-wechat-payment`, `sdkwork-open-stripe`, `sdkwork-open-paypal`, `sdkwork-open-adyen`, `sdkwork-open-payment` | `sdkwork-payment-providers`, `sdkwork-cloudrouter` |
| Cloud and object storage | `sdkwork-open-aws`, `sdkwork-open-aliyun`, `sdkwork-open-tencentcloud`, `sdkwork-open-azure`, `sdkwork-open-cloudflare`, `sdkwork-open-dnspod`, `sdkwork-open-volcengine`, `sdkwork-open-storage`, `sdkwork-open-storage-s3`, `sdkwork-open-storage-opendal` | `sdkwork-drive`, `sdkwork-deployments`, `sdkwork-im`, `sdkwork-messaging`, `sdkwork-webserver` |
| Email and SMS | `sdkwork-open-sendgrid`, `sdkwork-open-resend`, `sdkwork-open-postmark`, `sdkwork-open-mailgun`, `sdkwork-open-smtp`, `sdkwork-open-imap`, `sdkwork-open-messaging` | `sdkwork-mail`, `sdkwork-messaging`, `sdkwork-iam` |
| Cloud push | `sdkwork-open-push` contracts and registry plus the APNs/FCM/HMS/Honor/Xiaomi/OPPO/vivo/Meizu/Web Push/WNS/SNS/Aliyun Push clients | `sdkwork-im` push adapters (signing, payload, token and response helpers) |
| Real-time audio/video | `sdkwork-open-agora`, `sdkwork-open-livekit`, `sdkwork-open-tencentcloud::rtc_open_api`, `sdkwork-open-aliyun::rtc_open_api`, `sdkwork-open-volcengine::rtc_open_api`, `sdkwork-open-rtc` | `sdkwork-rtc` provider plugins |
| Web search and device protocols | `sdkwork-open-websearch` (DuckDuckGo Instant Answer, SearXNG), `sdkwork-open-goofish` (LWP WebSocket frames, ACK, cookie identity, sync payload decode) | `sdkwork-knowledgebase`, `sdkwork-customerservice` |
| ACME and DNS | `sdkwork-open-acme` (directory/CAA profiles, DNS-01 helpers, certificate identifiers), Aliyun/Cloudflare/DNSPod DNS helpers | `sdkwork-webserver-acme-service`, `sdkwork-deployments` |

## Consumer migration matrix

| Repository | Centralized integration surface | Status |
| --- | --- | --- |
| `sdkwork-iam` | WeChat OAuth/component/customer-service protocol, WeChat payment OAuth URL, Google token helpers, Alipay OAuth signing, Apple client secret, OIDC id_token claim validation | Delegated; open-libs guard passes |
| `sdkwork-drive` | S3/OpenDAL endpoint classification, S3 vendor-key aliases, backup regional endpoints | Delegated; open-libs guard passes |
| `sdkwork-payment` | Alipay/WeChat Pay/Stripe/PayPal/Adyen adapters, webhook verification and notification self-signing | Delegated; open-libs guard passes |
| `sdkwork-order` | No direct third-party protocol; integration account adapter calls the internal gateway | Audited; open-libs guard passes |
| `sdkwork-rtc` | Token/signing and response normalization for Tencent, Agora, Aliyun, LiveKit and Volcengine RTC plugins | Delegated; open-libs guard passes |
| `sdkwork-cloudrouter` | Provider adapter signing and model-gateway path/version helpers | Delegated; open-libs guard passes |
| `sdkwork-knowledgebase` | Knowledge-engine endpoint/body/envelope adapters, WeChat callback protocol, public web search | Delegated; open-libs guard passes |
| `sdkwork-deployments` | GitHub webhook verification, Aliyun/Tencent/Cloudflare CDN usage clients, ACME/CAA and certificate issuance, provider signing test vectors | Delegated; open-libs guard passes |
| `sdkwork-webserver` | ACME CA/CAA/directory profiles and DNS provider request/response helpers; unused crypto dependencies removed | Delegated; open-libs guard passes |
| `sdkwork-im` | S3 presigned URLs via `sdkwork-open-aws`, APNs/FCM signing, payload, token and response helpers | Delegated; open-libs guard passes |
| `sdkwork-voice` | Provider webhook HMAC verification and provider generation adapters | Delegated; open-libs guard passes |
| `sdkwork-tts` | Aliyun/Google/OpenAI/Volcengine TTS clients; HuggingFace Hub client re-export | Delegated; open-libs guard passes |
| `sdkwork-mail` | SMTP and IMAP transports | Delegated; open-libs guard passes |
| `sdkwork-customerservice` | Goofish LWP WebSocket protocol and sync-payload decoding | Delegated; open-libs guard passes |
| `sdkwork-messaging` | Aliyun and Tencent Cloud SMS clients | Delegated; open-libs guard passes |

## Non-Rust boundaries and remaining frontend items

Provider SDK integrations that run only in Node or the browser cannot import the Rust
workspace. Their documented exceptions live in each repository's
`specs/open-libs-exceptions.json`:

- `sdkwork-birdcoder2` and `sdkwork-daxuedazi`: Electron Node Tencent COS and AWS S3 SDKs
- `sdkwork-cloudrouter`: browser Stripe.js/Elements
- `sdkwork-rtc`: browser `trtc-sdk-v5`
- `sdkwork-videogen`: Node AWS S3 SDK packages

An all-repository `check-open-libs-standard.mjs` audit passes for every Rust backend
repository. Two non-Rust frontend repositories remain flagged:

- `sdkwork-birdcoder2-flutter-mobile` — JavaScript runtime model-provider endpoints under
  `runtime/bridge` and `runtime/media`
- `sdkwork-OpenMausBot` — TypeScript frontend model-provider endpoints

Those files cannot consume the Rust crate workspace directly and remain outside the Rust
backend centralization boundary; they need frontend-owned handling or governed exceptions.
Feature gaps inside `sdkwork-open-libs` itself (for example Apple App Store Server
Notifications JWS chain verification) are tracked in [the platform matrix](../platforms/README.md)
and are not consumer-local protocol implementations.

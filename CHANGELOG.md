# Changelog

## 0.4.0 - 2027-01-01

- Added provider-neutral cloud, object storage, messaging, and RTC capability crates (`sdkwork-open-cloud`, `sdkwork-open-storage`, `sdkwork-open-messaging`, `sdkwork-open-rtc`).
- Added cloud/platform adapters: AWS (SigV4, S3, SES, EC2), Alibaba Cloud (RPC, OSS, ECS, SMS, DirectMail, RTC), Tencent Cloud (TC3, COS, CVM, SMS, SES, TRTC), Microsoft Azure (Entra ID, Blob, Graph mail, ARM), plus Agora and LiveKit RTC token adapters.
- Added email provider adapters for SendGrid, Resend, Postmark, and Mailgun, and payment clients for Stripe and PayPal.
- Expanded the open-libs compliance guard to recognize cloud/storage/messaging/RTC provider hosts and SDK dependencies.
- Added non-JSON text response support to `sdkwork-open-alipay` for redirect/form pay methods; `sdkwork-payment-providers` Alipay adapter now delegates gateway execution and notification verification to `sdkwork-open-alipay`.
- Extended `sdkwork-open-stripe` and `sdkwork-open-paypal` with retrying HTTP clients, token caching (PayPal), and webhook verification; `sdkwork-payment-providers` Stripe/PayPal adapters now delegate transport, auth, idempotency and webhook verification to open-libs.
- Added `sdkwork-open-smtp` (lettre-based SMTP transport with retry and validation) and migrated `sdkwork-mail` SMTP plugin onto it.
- Added Volcengine RTC token support (`sdkwork-open-volcengine`) and delegated sdkwork-rtc Agora/Aliyun/Tencent/LiveKit/Volcengine plugin token generation to open-libs.
- Added reusable Tencent Cloud TC3 request signing (`sdkwork-open-tencentcloud::tc3`) plus Tencent Cloud and Volcengine RTC OpenAPI request builders and signing modules; sdkwork-rtc Tencent/Volcengine plugin OpenAPI wrappers now delegate request bodies, action metadata, and signatures to open-libs.
- Added Agora, Alibaba Cloud, and LiveKit RTC OpenAPI query request builders to their open-libs platform crates; sdkwork-rtc plugin OpenAPI wrappers now delegate provider query parameter names, ordering, headers, and request shape to open-libs.
- Added shared HMAC-SHA256 webhook verification helpers (`sdkwork-open-core::webhook`) and LiveKit Bearer webhook verification (`sdkwork-open-livekit::webhook`); `sdkwork-communication-rtc-service` now delegates RTC webhook signature verification and signing helpers to open-libs.
- Added built-in cloud object-storage provider descriptors (`sdkwork-open-storage::providers`) with endpoint, region, console, credential-label, and S3 compatibility metadata; sdkwork-drive provider bootstrap, S3 profile defaults, CORS XML namespace, and test fixtures now consume the open-libs catalog.
- Added `sdkwork-open-github` with GitHub API/OAuth endpoint metadata, authorization URL construction, OAuth authorization-code exchange, authenticated REST user/repository/issue clients with Link pagination, and public repository lookup; `sdkwork-github` provider adapter and service now delegate protocol work to open-libs.
- Added Alibaba Cloud and Tencent Cloud CDN usage query clients (`sdkwork-open-aliyun::cdn`, `sdkwork-open-tencentcloud::cdn`) with endpoint/action/version metadata, request construction, TC3/RPC signing delegation, response helpers, and interval selection; `sdkwork-deployments` CDN adapters now delegate protocol work to open-libs.

## 0.3.0 - 2027-01-01

- Added the unified OAuth provider registry and client in `sdkwork-open::oauth`: 25 built-in providers with endpoints/scopes/capabilities, authorization-code exchange (form/JSON/basic auth/PKCE, Alipay signed gateway, Apple client-secret JWT, WeChat query encoding), identity/userinfo resolution (bearer/query/JSON/form/QQ JSONP/Alipay), WeChat mini-program login and phone exchange, and OIDC `id_token` JWKS verification.
- Added mock-transport regression tests for the OAuth registry, token exchange, identity resolution, and RS256 verification.
- Aligned the workspace contract with `sdkwork-specs/OPEN_LIBS_SPEC.md`; consumers now integrate all third-party open platforms through this repository.

## 0.2.0 - 2027-01-01

- Moved the workspace to `sdkwork-open-libs` as the unified multi-platform open API repository.
- Added `sdkwork-open-core` and migrated the WeChat protocol/integration crates onto it while preserving the WeChat public API and all 1079 catalog entries.
- Added Alipay (RSA2 gateway, OAuth, ISV app_auth_token, trade payments, notify verification).
- Added Weibo (OAuth2, users, statuses, generic REST).
- Added X API v2 (OAuth2 PKCE, bearer, tweets, users, generic REST).
- Added Meta Graph API (Facebook Login, Graph, Instagram, WhatsApp, webhook verification).
- Added Google (OAuth2, service-account RS256 JWT, REST client, Google Pay payment-data parsing).
- Added Apple (Sign in with Apple ES256, App Store Server API, Apple Pay merchant validation/token parsing).
- Added `sdkwork-open-payment` common models/provider trait and adapters for WeChat Pay and Alipay.
- Alignment increment: Alipay trade.create + mini program payment scene; Weibo comments/follow/favorites/short-url/rate-limit; X likes/bookmarks + OAuth1.0a/media upload; Meta typed webhook parsing; Google and Apple ID token JWKS verification.

## 0.1.0 - 2027-01-01

- Added Rust workspace with protocol, open-platform, mini program, official account, payment, video channel, and facade crates.
- Added mode-independent `WechatApp` for enterprise direct access and service-provider (component/authorizer) access.
- Added complete WeChat official documentation endpoint catalog for mini program, service account, subscription account, and video channels.
- Added typed APIs for core capabilities in each domain, HMAC/RSA/AES helpers, payment APIv3/v2 clients, and mock-transport tests.

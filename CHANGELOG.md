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
- Extended `sdkwork-open-github` with repository import protocol support (public repo URL parsing, raw source URLs, branch/tree lookup, raw file fetch, blob/tree/commit creation and ref update) plus PATCH support in the shared HTTP transport; knowledgebase GitHub import now delegates protocol work to open-libs.
- Added `sdkwork-open-huawei` AppStage knowledge request/response helpers and a Tencent Cloud LKEAP retrieval request/TC3 signing module; knowledgebase Huawei/Tencent knowledge engine adapters now delegate endpoint metadata, request construction, signing, and response parsing to open-libs.
- Added a reusable Alibaba Cloud RPC signed-GET URL helper and `sdkwork-open-aliyun::dns` endpoint/action metadata; `sdkwork-webserver` ACME Aliyun DNS-01 request signing now delegates to open-libs.
- Added `sdkwork-open-messaging::providers` with canonical email/SMS provider default configurations; messaging backend SMS dispatch now uses open-libs Aliyun/Tencent SMS clients instead of local HTTP/signing code.
- Added `scripts/generate-messaging-provider-endpoints.mjs` to generate the messaging frontend endpoint catalog from open-libs provider defaults; messaging admin frontend catalogs and tests now consume generated constants.
- Added `scripts/generate-storage-provider-endpoints.mjs` to generate drive frontend storage endpoint hints from the open-libs storage provider catalog; drive storage provider configuration now consumes generated constants.
- Added `sdkwork-open-model` with model-provider gateway endpoint metadata and `scripts/generate-model-gateway-endpoints.mjs`; cloudrouter, modelkit, and local-router frontends now consume generated endpoint constants.
- Added `sdkwork-open-core::social` social-platform display defaults and `scripts/generate-social-platform-defaults.mjs`; cloudrouter frontend social-platform metadata and backend site-settings defaults now consume the generated/open-libs values.
- Extended `sdkwork-open-model` with Alibaba Cloud Model Studio API reference URLs and synced them through the model-gateway catalog generator to `sdkwork-vhtml`; fixed the generator to parse multiline constants and validate generated catalogs with `--check`.
- Added GitHub `WEB_BASE` and social `X_PROFILE_BASE_URL` metadata plus `scripts/generate-provider-base-urls.mjs`; `sdkwork-dsh-harness-remote` app update/social links now consume generated open-libs base URLs.
- Expanded provider metadata with Google/GitHub login origins, X/Douyin API origins, Qwen/Model Studio API origins, and Dart/browser catalog outputs; `sdkwork-daxuedazi` model presets, provider scripts, and supporting apps now consume generated metadata.
- Added `sdkwork-open-core::external_links` and `scripts/generate-display-links.mjs`; knowledgebase and agentstudio display-only links now consume generated metadata.
- Extended the provider base URL generator with Python output and script targets for `sdkwork-xiaozhi-esp32` and `sdkwork-video-cut`; both repositories now consume generated metadata and have empty exception records.
- Moved the rich object-storage contract and S3/OpenDAL adapters into `sdkwork-open-storage-contract`, `sdkwork-open-storage-s3`, and `sdkwork-open-storage-opendal`; `sdkwork-drive` now re-exports them and no longer declares `aws-sdk-s3` or `opendal` directly.
- Added Alibaba Cloud NLS TTS clients (`CreateToken` and RESTful streaming synthesis) to `sdkwork-open-aliyun::tts`; `sdkwork-tts` now delegates its Aliyun channel to these clients and wires the channel into the server core.
- Added regional storage endpoint metadata (Aliyun OSS and Tencent COS Hong Kong) and a JS catalog target to the storage endpoint generator; `sdkwork-birdcoder2-flutter-mobile`'s publish smoke fixture now consumes generated metadata.
- Added the missing `sdkwork-tts` debug module (`WeightDiagnostics`, `ComponentReport`, `Validator`, `ValidationConfig`) with safetensors/JSON golden validation tests.
- Added Google Cloud Text-to-Speech clients (`text.synthesize` and global `voices.list`) and a Volcengine Speech TTS client (`SubmitTask` with V4 HMAC-SHA256 signing); `sdkwork-tts` Google and Volcengine channels now delegate to these open-libs clients.
- Added OpenAI endpoint metadata (`sdkwork-open-model::openai`); the `sdkwork-tts` OpenAI channel now consumes it. Extended the open-libs guard with `texttospeech.googleapis.com` and `openspeech.bytedance.com`.
- Added Anthropic endpoint metadata (`sdkwork-open-model::anthropic`) and extended the model gateway generator to merge model gateway, OpenAI, and Anthropic metadata and to emit JavaScript catalogs for cloudrouter and video-cut scripts.
- Migrated OpenAI/Anthropic endpoint literals in the memory OpenAI provider, video-cut, codebox, and cloudrouter vendor/install/audit paths to open-libs-generated metadata; fixed the cloudrouter vendor catalog generator so its constant references are reproducible.
- Extended the model gateway generator with agentstudio infrastructure and local-router relay targets; enabled `api.openai.com` and `api.anthropic.com` in the guard (and skipped ignored `.artifacts` build output). Migrated the remaining OpenAI/Anthropic endpoint literals in agentstudio, modelkit, local-router, birdcoder2, and daxuedazi.
- Added Gemini and OpenRouter endpoint metadata (`sdkwork-open-model::gemini`, `::openrouter`), regenerated model gateway catalogs (28 constants), enabled `generativelanguage.googleapis.com` and `openrouter.ai` in the guard, and migrated those endpoint literals across cloudrouter, codebox, agentstudio, modelkit, local-router, video-cut, birdcoder2, and daxuedazi.
- Added `sdkwork-open-model::model_providers` with DeepSeek, Moonshot, Zhipu, MiniMax, xAI, Baidu Qianfan, and Hunyuan endpoint metadata (45 generated constants) plus a generated JS catalog target for `sdkwork-models`; migrated those endpoints in cloudrouter, codebox, local-router, modelkit, video-cut, and sdkwork-models.
- Added DeepSeek tools/search/models/anthropic-v1 constants (49 generated constants total) and generated catalogs for the birdcoder2/daxuedazi account, settings, OEM, LLM, web, script, and snapshot packages; migrated the remaining 64 DeepSeek endpoint literals and enabled the eight additional model-provider hosts in the guard.
- Added Google OAuth scope constants (`sdkwork-open-google::scopes`) and a GitHub raw-source provider base URL catalog target; migrated WeChat Pay merchant base URL in cloudrouter/payment, Google OAuth scopes in im/iam, and GitHub raw URL construction in birdcoder2/daxuedazi/codebox. Enabled `api.mch.weixin.qq.com`, `www.googleapis.com`, and `raw.githubusercontent.com` in the guard.
- Added `sdkwork-open-google::fcm` endpoint helpers (origin, legacy send URL, HTTP v1 send URL builder); the IM FCM adapter now consumes them. Guard also covers `fcm.googleapis.com`, Apple StoreKit/Apple Pay gateway hosts, Submail, and 253 SMS.
- Moved FCM OAuth service-account JWT assertions, HTTP v1/legacy message body builders, and response parsing into `sdkwork-open-google::fcm`; the IM push-fcm adapter now delegates to them and drops its local `jsonwebtoken` dependency.
- Extended `sdkwork-wechat-payment` with X.509 platform-certificate verification (`PlatformVerifier::from_certificate_pem`) and raw AES-256-GCM notification decryption (`decrypt_notification_bytes`); the `sdkwork-payment` WeChat Pay adapter now delegates signing, verification (public-key and certificate modes), and notification decryption to open-libs.
- Added `sdkwork-open-apple::apns` endpoint/URL helpers, ES256 provider-token assertions, payload construction, and response parsing; the IM APNs adapter now delegates to it and drops local `jsonwebtoken`/`serde` usage. Guard covers `api.push.apple.com` and `api.sandbox.push.apple.com`.
- Removed the unused direct `lettre` dependency from the `sdkwork-mail` SMTP plugin; the guard now also flags direct `lettre` and AWS Rust SDK dependencies (`aws-config`, `aws-credential-types`, `aws-sigv4`, `aws-types`).
- Added `sdkwork-open-adyen` with Checkout API endpoint/version/path/header metadata and standard-webhook HMAC signing/verification; the `sdkwork-payment` Adyen adapter now delegates those protocol helpers to open-libs. Guard covers `checkout-test.adyen.com` and `checkout-live.adyen.com`.
- Added reusable Alipay RSA2 content helpers (`sign_content`, `verify_signature`, `load_public_key`) and `ALIPAY_SANDBOX_GATEWAY` to `sdkwork-open-alipay`; the `sdkwork-payment` Alipay adapter now delegates signing, notification verification, and key parsing to open-libs. Guard covers `openapi-sandbox.dl.alipaydev.com`.
- Added `sdkwork-open-cloudflare` with Cloudflare API v4/GraphQL endpoints, CDN usage request/response parsing, and DNS URL/payload/response helpers; the deployments Cloudflare CDN puller and the webserver Cloudflare DNS-01 presenter now delegate their protocol definitions to open-libs. Guard coverage for `api.cloudflare.com` is deferred because a frontend Postman example embeds the endpoint and frontend work is outside the current backend Rust scope.
- Added `sdkwork-open-dnspod` with DNSPod API endpoint/action metadata, login-token and common form-field helpers, and response/numeric parsing schemas; the webserver DNSPod DNS-01 presenter now delegates those protocol definitions to open-libs. Guard covers `dnsapi.cn`.
- Added `sdkwork-open-acme` with ACME directory URL constants, CA capability/CAA profiles, directory normalization, and wire `caProfile` mapping; the webserver ACME service/repository runtime and deployments issuance/tls-control code now delegate CA directory metadata to open-libs. Guard coverage for CA directory hosts is deferred until the ACME engine and installer configuration move; generic guard host matching would flag packaging/env templates that embed CA URLs.
- Added the `sdkwork-open-openai` platform crate with an OpenAI text-to-speech client (`synthesize`, `list_models`, endpoint overrides, provider error mapping); `sdkwork-tts` OpenAI channel now delegates to it and no longer keeps local reqwest request/response protocol code.
- Added Alibaba Cloud Intelligent Speech endpoint metadata (`sdkwork-open-aliyun::tts`) and migrated the sdkwork-tts Aliyun channel default endpoint to open-libs.
- Migrated `sdkwork-iam` WeChat official-account and mini-program login networking (classic/stable tokens, custom menu get/create, QR creation, mini-program code and URL link) to `sdkwork-open-libs` WeChat clients; IAM keeps its PostgreSQL token cache, retry policy, menu validation, and response mapping.
- Migrated the `sdkwork-iam` WeChat Open Platform component adapter to `sdkwork-open-libs` (component token, ticket push, pre-auth, authorization exchange, authorizer refresh/info, menus, custom text, and mini-program operations), adding explicit component-token, authorizer-refresh, domain and privacy APIs plus authorization URL builders; removed the last IAM open-libs exception. The migration also corrects `start_push_ticket` to send `component_secret` and `release_code` to send an explicit empty JSON object.
- Migrated the `sdkwork-cloudrouter` Stripe payment adapter's HTTP transport and webhook signature verification to `sdkwork-open-stripe::StripeClient` and open-libs verification helpers.
- Migrated the `sdkwork-cloudrouter` PayPal payment adapter's HTTP/token transport to `sdkwork-open-paypal::PayPalClient` with cached OAuth tokens and retries.
- Migrated the `sdkwork-cloudrouter` Alipay payment adapter's gateway endpoint and request/notify canonical signature content construction to open-libs Alipay helpers while retaining injected signer and HTTP client compatibility.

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

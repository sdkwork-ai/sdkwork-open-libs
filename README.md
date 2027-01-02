# sdkwork-open-libs
repository-kind: foundation-dependency

SDKWork 统一开放平台 Rust 客户端仓库：在一个多 crate 工作区中管理微信、支付宝、微博、X、Meta、Google、Apple 等开放平台接入，以及微信支付、支付宝、Google Pay、Apple Pay 等支付能力。

## 设计目标

- **统一管理**：不同开放平台按 crate 隔离，共享 `sdkwork-open-core` 的传输、错误、Token Provider、查询/分片与 PKCE 能力。
- **模式透明**：业务代码只依赖平台客户端；企业自主接入与平台服务商/ISV/服务账号/团队密钥模式通过凭据与 Token Provider 切换。
- **行业对齐**：Webhook 先验签再解密；OAuth 支持 PKCE；支付金额使用整数最小货币单位，避免浮点；APIv3 / RSA2 / ES256 JWS 等按各平台官方规范实现。
- **可测试**：所有 HTTP 调用通过 `HttpTransport` 注入，测试使用内存 `MockTransport`，不访问网络。

## Crates

| Crate | 责任 |
| --- | --- |
| `sdkwork-open-core` | 跨平台核心：HTTP 传输、错误、Token Provider、查询/分片、PKCE、MockTransport |
| `sdkwork-wechat-protocol` | 微信协议层：微信配置、应用句柄、签名/AES/XML、1079 条官方接口目录 |
| `sdkwork-wechat-open-platform` | 微信开放平台服务商模式：component token、预授权、授权查询、authorizer token 刷新 |
| `sdkwork-wechat-miniprogram` | 小程序服务端 API |
| `sdkwork-wechat-official-account` | 公众号订阅号/服务号 API |
| `sdkwork-wechat-payment` | 微信支付 APIv3（直连/服务商）、APIv2 XML、通知验签解密、公共支付适配器 |
| `sdkwork-wechat-channels` | 视频号 API |
| `sdkwork-wechat` | 微信门面 crate |
| `sdkwork-open-alipay` | 支付宝网关 RSA2 签名、OAuth、ISV `app_auth_token`、交易支付、异步通知验签、公共支付适配器 |
| `sdkwork-open-weibo` | 微博 OAuth2、用户与状态 API、通用 REST |
| `sdkwork-open-x` | X API v2：OAuth2 PKCE、Bearer、推文、用户、通用 REST |
| `sdkwork-open-meta` | Meta Graph API：Facebook Login、Graph、Instagram、WhatsApp、Webhook 验签 |
| `sdkwork-open-google` | Google OAuth2、Service Account RS256 JWT、通用 REST、Google Pay 支付数据 |
| `sdkwork-open-apple` | Sign in with Apple（ES256）、App Store Server API、Apple Pay 商户校验与支付令牌模型 |
| `sdkwork-open-payment` | 公共支付模型与 `PaymentProvider` trait（整数金额、币种、状态归一化） |
| `sdkwork-open-cloud` | 云计算能力契约（实例/启停/状态归一化） |
| `sdkwork-open-storage` | 对象存储能力契约 |
| `sdkwork-open-messaging` | 邮箱/短信消息能力契约 |
| `sdkwork-open-push` | 云推送能力契约、统一结果与厂商注册表（平台/设备类型/凭证字段） |
| `sdkwork-open-xiaomi` | 小米 MiPush v3 推送 |
| `sdkwork-open-oppo` | OPPO Push 鉴权与通知单推 |
| `sdkwork-open-vivo` | vivo Push 鉴权与单推 |
| `sdkwork-open-honor` | 荣耀 Push Kit 服务端接入 |
| `sdkwork-open-meizu` | 魅族 Flyme Push 签名推送 |
| `sdkwork-open-webpush` | 标准 Web Push（VAPID + RFC 8291 aes128gcm） |
| `sdkwork-open-wns` | Windows WNS Toast 推送 |
| `sdkwork-open-apple::apns` | APNs HTTP/2 Token 推送（`ApnsClient`） |
| `sdkwork-open-google::fcm` | FCM HTTP v1 推送（`FcmClient`） |
| `sdkwork-open-huawei::push` | 华为 Push Kit（`HmsClient`） |
| `sdkwork-open-aliyun::push` | 阿里云移动推送 EMAS（`AliyunPushClient`） |
| `sdkwork-open-aws::sns` | Amazon SNS 移动推送（`SnsClient`） |
| `sdkwork-open-rtc` | 实时音视频 Token 能力契约 |
| `sdkwork-open-aws` | AWS SigV4、S3、SES、EC2 |
| `sdkwork-open-aliyun` | 阿里云 RPC、OSS、ECS、短信、DirectMail、RTC |
| `sdkwork-open-tencentcloud` | 腾讯云 TC3、COS、CVM、短信、SES、TRTC |
| `sdkwork-open-azure` | 微软 Azure Entra ID、Blob、Graph 邮件、ARM |
| `sdkwork-open-sendgrid` / `resend` / `postmark` / `mailgun` | 邮箱提供商适配器 |
| `sdkwork-open-stripe` / `paypal` | 支付提供商客户端 |
| `sdkwork-open-agora` / `livekit` | 实时音视频 Token 适配器 |
| `sdkwork-open` | 全平台门面 crate |

## 接入模式矩阵

| 平台 | 自主接入 | 服务商/委托模式 |
| --- | --- | --- |
| 微信小程序/公众号 | `AppCredentials::Direct`（appid + secret） | `AppCredentials::Component` + component/authorizer token |
| 微信支付 | `PaymentClient`（mchid + 商户私钥） | `PartnerPaymentClient`（sp_mchid + sub_mchid） |
| 支付宝 | `AlipayClient`（app_id + 应用私钥 RSA2） | 同一客户端 + `app_auth_token`（ISV） |
| 微博 | OAuth2 access token | 无 ISV 模式；多租户通过 token provider 注入 |
| X | OAuth2 PKCE 用户令牌或 App-only Bearer | 无 ISV 模式；多租户 token provider |
| Meta | Facebook Login 用户/页面令牌 | 系统用户/业务令牌通过 token provider 注入 |
| Google | OAuth2 用户令牌或 API Key | Service Account RS256 JWT（可带 subject 委托） |
| Apple | Team ID + Key ID + `.p8` ES256 JWT | Sign in with Apple / App Store Server API / Apple Pay 商户证书 mTLS |

## 支付能力

- 微信支付：APIv3 直连/服务商下单、查单、关单、退款、分账、通知验签 AES-GCM 解密；APIv2 XML 基础能力。
- 支付宝：`alipay.trade.precreate`、page/wap/app 支付、查询、退款、关单、异步通知验签；`PaymentProvider` 适配。
- Google Pay：解析 `PaymentData`，提取 `PAYMENT_GATEWAY` 令牌，识别 `DIRECT` ECv2 并保留原始令牌（ECv2 直接解密需 PCI DSS 与 Google Tink/商户密钥，本库不冒充实现）。
- Apple Pay：商户校验请求（需调用方提供 mTLS 传输层）、支付令牌信封解析；令牌解密由 PSP/收单机构完成。
- 公共支付层：`Money`/`Currency` 使用整数最小单位与精确十进制解析；`PaymentProvider` 统一创建、查询、退款、通知验证。

## 接口覆盖

- 微信：`sdkwork-wechat-protocol::catalog` 收录 1079 个官方接口（小程序 434、服务号 209、订阅号 135、视频号 49、开放平台 252），详见 [docs/api/COVERAGE.md](docs/api/COVERAGE.md)。
- 其他平台：支付宝通过 `execute` / `execute_params` 支持任意网关方法；微博、X、Meta、Google、Apple 提供核心类型化方法 + 通用 REST 调用，详见 [docs/api/OPEN_PLATFORM_COVERAGE.md](docs/api/OPEN_PLATFORM_COVERAGE.md) 与 [docs/platforms/README.md](docs/platforms/README.md)。
- 消费方收归与能力归属见 [docs/api/MIGRATION_STATUS.md](docs/api/MIGRATION_STATUS.md)。

## 使用示例

```rust
use sdkwork_open::{alipay::AlipayCredentials, wechat::MiniProgramClient};
use sdkwork_open::core::WechatApp;

let app = WechatApp::direct("wx_appid", "app_secret")?;
let mini = MiniProgramClient::new(app);
let _ = mini;
let _credentials = AlipayCredentials::new("2021000000000000", "-----BEGIN PRIVATE KEY-----\n...\n-----END PRIVATE KEY-----");
# Ok::<(), sdkwork_open::core::Error>(())
```

## 统一 OAuth 接入

所有第三方 OAuth/OIDC 登录的提供方元数据、授权码交换、身份/userinfo 解析、微信小程序登录与手机号交换、OIDC `id_token` 校验都在 `sdkwork_open::oauth` 中定义。下游（如 `sdkwork-iam`）只做持久化、策略与声明映射：

```rust
use sdkwork_open::oauth::{OAuthClientConfig, exchange_authorization_code};

let config = OAuthClientConfig::new("google", "client_id", "client_secret")?;
let token = exchange_authorization_code(&config, "code", "https://app.example.com/cb", None).await?;
```

规范依据：

- [../sdkwork-specs/OPEN_LIBS_SPEC.md](../sdkwork-specs/OPEN_LIBS_SPEC.md)
- [specs/OPEN_PLATFORM_STANDARD.md](specs/OPEN_PLATFORM_STANDARD.md)

## 验证

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node ../sdkwork-specs/tools/check-rust-crate-naming-standard.mjs --root .
node ../sdkwork-specs/tools/audit-repository-baseline.mjs --root .
node ../sdkwork-specs/tools/check-open-libs-standard.mjs --root .  # owner repository: skipped by design
```

## 文档

- [docs/README.md](docs/README.md)
- [docs/product/prd/PRD.md](docs/product/prd/PRD.md)
- [docs/platforms/README.md](docs/platforms/README.md)
- [docs/api/COVERAGE.md](docs/api/COVERAGE.md)
- [docs/api/OPEN_PLATFORM_COVERAGE.md](docs/api/OPEN_PLATFORM_COVERAGE.md)
- [docs/architecture/tech/TECH_ARCHITECTURE.md](docs/architecture/tech/TECH_ARCHITECTURE.md)
- [specs/WECHAT_OPEN_API_STANDARD.md](specs/WECHAT_OPEN_API_STANDARD.md)
- [specs/OPEN_PLATFORM_STANDARD.md](specs/OPEN_PLATFORM_STANDARD.md)
- [AGENTS.md](AGENTS.md)

## License

AGPL-3.0-or-later

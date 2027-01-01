# SDKWork WeChat Open API Library PRD

Status: active  
Owner: SDKWork maintainers  
Specs: REQUIREMENTS_SPEC.md, DOCUMENTATION_SPEC.md  

## 1. Background And Problem

SDKWork 的多个 Rust 模块需要调用微信开放接口（小程序、公众号订阅号/服务号、视频号、微信支付、开放平台第三方平台）。此前各模块各自实现 HTTP 调用与令牌管理，重复处理错误码、签名、AES 回调解密、服务商模式与自主接入模式的差异，导致行为不一致且难以测试。

## 2. Target Users

- 使用 Rust 开发 SDKWork 业务模块的后端工程师。
- 需要同时支持企业自主接入与微信服务商（第三方平台）模式的集成工程师。
- 负责支付、消息、内容发布等能力的平台团队。

## 3. Goals And Non-Goals

**Goals**

- 提供统一、模式无关的 `WechatApp` / `WechatApi` 业务调用入口。
- 业务域按 crate 拆分：小程序、公众号、视频号、支付、开放平台，彼此不依赖。
- 通过官方文档索引生成完整接口目录（1079 个接口），提供通用 JSON 调用逃生口。
- 对高频接口提供强类型请求/响应封装与文档。
- 服务商模式与自主接入模式在认证层透明切换，登录与网页授权自动选择正确微信端点。

**Non-Goals**

- 不提供可运行应用程序、HTTP 服务、管理后台或部署清单。
- 不负责凭证持久化；令牌/刷新令牌存储由调用方通过 trait 或存储实现提供。
- 不自动重试非幂等业务写操作；仅在 access token 失效时重试一次。
- 不对接前端小程序/浏览器 SDK。

## 4. Scope

| 能力域 | 范围 |
| --- | --- |
| 协议层 | HTTP 传输抽象、错误、令牌提供者、签名/AES/XML 工具、接口目录 |
| 开放平台 | component token、预授权、授权查询、authorizer token 刷新、授权方详情/列表/选项、ticket 回调 |
| 小程序 | 登录、用户手机号/加密密钥、小程序码与链接、订阅消息、客服、内容安全、素材、数据分析、代码/审核/发布、直播 |
| 公众号 | 订阅号与服务号共享菜单、消息、素材、草稿、发布、留言、用户、二维码、统计、JSSDK、客服、回调；服务号模板消息/网页授权 |
| 支付 | APIv3 直连与服务商下单/查单/关单/退款、分账、通知验签解密、调起支付参数；APIv2 XML 下单/查询/关单/退款/通知 |
| 视频号 | 直播记录与看板、留资、电商罗盘、橱窗、本地生活团购/券核销/订单/资金/售后 |

## 5. User Scenarios

1. 企业小程序后端使用 `appid + secret` 调用 `jscode2session`、手机号和订阅消息。
2. 服务商平台通过 `component_verify_ticket` 获取 component token，授权后为多个作者方创建 `WechatApp`，业务代码保持不变。
3. 公众号服务号发送模板消息、创建草稿并发布文章，服务商模式下自动使用 authorizer token。
4. 支付系统在直连商户与服务商模式下创建 JSAPI 订单、验签解密支付通知、发起退款与分账。
5. 视频号电商服务商读取直播记录、橱窗商品、本地生活券和订单。

## 6. Success Metrics

- `cargo test --workspace` 全绿，且覆盖协议重试、组件令牌、回调解密、支付签名与验签。
- `cargo clippy --workspace --all-targets -- -D warnings` 通过。
- 接口目录与官方文档索引数量一致（1079）。
- 域 crate 之间无依赖边（仅依赖 `sdkwork-wechat-protocol`）。

## 7. Phases

1. 协议层与接口目录（已完成）。
2. 开放平台、小程序、公众号、视频号、支付核心模块（已完成）。
3. 支付 APIv2 XML 与通用 APIv3 逃生口（已完成）。
4. 后续：按需将剩余官方目录端点提升为强类型封装，并补充更多真实沙箱集成测试。

## 8. Linked Requirements

- `specs/WECHAT_OPEN_API_STANDARD.md`
- `docs/architecture/tech/TECH_ARCHITECTURE.md`
- `docs/api/COVERAGE.md`

## 9. Open Questions

- 是否需要在独立的 `sdkwork-wechat-store` crate 中完整封装微信小店（非视频号）接口。
- 是否需要为支付 APIv3 新增转账、红包、支付分等服务的强类型模块。
- 是否需要提供可选的令牌 Redis/数据库存储实现（当前只定义 trait）。
## 10. Multi-Platform Expansion (v0.2.0)

### 10.1 Goals

- Consolidate all open-platform clients in `sdkwork-open-libs` instead of one repository per platform.
- Keep platform crates independent through shared `sdkwork-open-core`.
- Add Alipay, Weibo, X, Meta, Google, and Apple open-platform clients with industry-standard auth/signing.
- Add payment capabilities for Alipay, Google Pay, and Apple Pay alongside WeChat Pay, plus a common `PaymentProvider` abstraction.

### 10.2 Scope And Capabilities

| Platform | Implemented in v0.2.0 |
| --- | --- |
| Core | transport, errors, token providers, PKCE, multipart, mock transport |
| Alipay | RSA2 gateway, OAuth, ISV `app_auth_token`, trade payments, notify verification, `PaymentProvider` |
| Weibo | OAuth2, users, statuses, generic REST |
| X | OAuth2 PKCE, Bearer, tweets, users, followers, generic REST |
| Meta | Facebook Login, Graph API, Instagram, WhatsApp Cloud API, webhook verification |
| Google | OAuth2, service-account RS256 JWT, generic REST, Google Pay payment-data parsing |
| Apple | Sign in with Apple ES256, App Store Server API, Apple Pay merchant validation/token parsing |
| Payment | exact Money/Currency, normalized statuses, `PaymentProvider`; WeChat Pay and Alipay adapters |

### 10.3 Non-Goals / Boundaries

- No merchant-side Google Pay ECv2 decryption (requires PCI DSS and Tink/merchant keys).
- No Apple Pay payment-token decryption (PSP/acquirer responsibility).
- No X OAuth1.0a signing and no Weibo ISV mode (neither platform requires/offers the same model in scope).
- No universal endpoint catalog for non-WeChat platforms yet; generic signed/REST calls cover any method.

### 10.4 Acceptance

- All platform crates compile and pass mock-transport tests.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` pass.
- WeChat 1079-endpoint catalog and existing WeChat tests remain green after migration.

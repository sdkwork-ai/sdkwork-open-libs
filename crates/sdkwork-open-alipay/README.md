# sdkwork-open-alipay

Alipay open-platform client with RSA2 gateway signing, OAuth, ISV mode, trade payments, and notify verification.

## Public API

- `AlipayClient::new` / `with_reqwest`; `AlipayCredentials` with `with_alipay_public_key`, `with_gateway`, `with_app_auth_token`.
- Generic signed gateway: `execute(method, biz_content)`, `execute_params(method, extra)`, `execute_typed`.
- OAuth: `user_authorize_url`, `app_auth_url`, `exchange_oauth_code`, `refresh_oauth_token`, `user_info`, `exchange_app_auth_code`.
- Trade: `trade_precreate`, `trade_query`, `trade_refund`, `trade_close`, `trade_page_pay_url`, `trade_wap_pay_url`, `trade_app_pay_string`.
- Notify: `verify_notify`, `parse_notify`.
- Implements `sdkwork_open_payment::PaymentProvider` for QrCode, WebRedirect, H5, MobileApp scenes, query, refund, notify.

## Mode

Direct: app id + RSA2 app private key. ISV/service provider: add `app_auth_token`; all requests carry it.

## Test

`cargo test -p sdkwork-open-alipay`

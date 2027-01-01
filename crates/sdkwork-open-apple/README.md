# sdkwork-open-apple

Apple open-platform client: Sign in with Apple, App Store Server API, and Apple Pay merchant validation.

## Public API

- `AppleKey` (team id, key id, `.p8` private key PEM) and `AppleJwtSigner` (ES256).
- `AppleAuthClient`: `client_secret`, `authorize_url`, `exchange_code`, `refresh_token`, `revoke_token`, `AppleToken`.
- `AppStoreServerClient`: Production/Sandbox, `get_transaction_info`, `get_subscription_statuses`, `get_transaction_history`.
- `ApplePayMerchantClient::request_merchant_session` (requires an mTLS-capable `HttpTransport`), `ApplePayMerchantSession`.
- `parse_apple_pay_payment_token`, `ApplePayPaymentToken`, `ApplePayTokenHeader`.

Apple Pay payment tokens are encrypted for the PSP/acquirer; the crate parses the envelope and does not perform merchant-side token decryption.

## Test

`cargo test -p sdkwork-open-apple`

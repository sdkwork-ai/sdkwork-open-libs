# sdkwork-open-google

Google open-platform client: OAuth2, service-account JWT, REST APIs, and Google Pay parsing.

## Public API

- `GoogleOAuthClient`: `authorize_url` (optional PKCE), `exchange_code` (optional code verifier), `refresh_token`, `revoke_token`, `user_info`, `GoogleToken`, `GoogleUserInfo`.
- `GoogleServiceAccount`: `new`, `with_subject`, `with_token_uri`, `jwt_assertion`, `fresh_jwt_assertion` (RS256).
- `GoogleServiceAccountTokenProvider`: cached `AccessTokenProvider`.
- `GoogleApiClient`: `new`, `with_token_provider`, `with_service_account`, `with_api_key`, `get_json`, `post_json`, `delete_json`.
- Google Pay: `parse_google_pay_payment_data`, `GooglePayPaymentData`, `GooglePayTokenization` (`PAYMENT_GATEWAY`/`DIRECT`/other).

Google Pay `PAYMENT_GATEWAY` tokens are forwarded to the PSP; `DIRECT` ECv2 tokens are exposed as raw tokens because merchant-side decryption requires PCI DSS scope and Google Tink/merchant private keys.

## Test

`cargo test -p sdkwork-open-google`

# sdkwork-open-weibo

Weibo open-platform client: OAuth2, users, statuses, and generic v2 API access.

## Public API

- `WeiboClient::new` (OAuth only), `with_static_token`, `with_token_provider`, `credentials`.
- OAuth: `oauth_authorize_url`, `exchange_code`, `refresh_token`, `revoke_token`.
- API: `verify_credentials`, `user_timeline`, `home_timeline`, `public_timeline`, `show_status`, `update_status`, `repost_status`, `destroy_status`, `users_show`, `get_json`, `post_form_json`.
- Models: `WeiboOAuthToken`, `WeiboUser`, `WeiboStatus`.

Weibo has no ISV/service-provider mode; multi-tenant callers inject per-user token providers.

## Test

`cargo test -p sdkwork-open-weibo`

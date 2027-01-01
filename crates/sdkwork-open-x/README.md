# sdkwork-open-x

X (Twitter) API v2 client with OAuth2 PKCE, bearer tokens, and typed tweet/user endpoints.

## Public API

- `XClient::app_only`, `XClient::user`, `XClient::with_token_provider`, `with_base_url`.
- `XOAuth2Client`: `authorization_url`, `exchange_code`, `refresh_token`, `revoke_token`, `XToken`.
- Typed: `create_tweet`, `delete_tweet`, `get_tweet`, `search_recent_tweets`, `get_user_by_username`, `get_user_by_id`, `get_me`, `get_user_tweets`, `get_followers`, `get_following`, `follow_user`, `unfollow_user`.
- Generic: `get_json`, `post_json`, `delete_json`; envelope `XEnvelope<T>`.

## Test

`cargo test -p sdkwork-open-x`

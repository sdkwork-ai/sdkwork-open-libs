# sdkwork-open-meta

Meta Graph API client: Facebook Login, Graph, Instagram, WhatsApp, and webhook verification.

## Public API

- `MetaClient::new`, `with_static_token`, `with_token_provider`; `MetaCredentials` with `with_version`, `with_graph_base`.
- OAuth: `oauth_authorize_url`, `exchange_code`, `extend_token`, `debug_token`.
- Graph: `me`, `object`, `publish_page_post`, `page_posts`, `get_json`, `post_json`, `delete_json`.
- Instagram: `instagram_media`, `create_instagram_container`, `publish_instagram_media`.
- WhatsApp Cloud API: `whatsapp_send_text`, `whatsapp_send_template`.
- Webhook: `verify_webhook_signature` (`X-Hub-Signature-256`), `verify_webhook_challenge`.

Graph requests include `appsecret_proof` automatically.

## Test

`cargo test -p sdkwork-open-meta`

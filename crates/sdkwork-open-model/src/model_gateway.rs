//! Model-provider gateway endpoint metadata.

/// Alibaba Cloud Model Studio (DashScope) OpenAI-compatible China base URL.
pub const DASHSCOPE_COMPATIBLE_BASE_URL: &str = "https://dashscope.aliyuncs.com/compatible-mode/v1";
/// Alibaba Cloud Model Studio (DashScope) OpenAI-compatible international base URL.
pub const DASHSCOPE_INTL_COMPATIBLE_BASE_URL: &str =
    "https://dashscope-intl.aliyuncs.com/compatible-mode/v1";
/// Alibaba Cloud Model Studio (DashScope) Anthropic-compatible China base URL.
pub const DASHSCOPE_ANTHROPIC_BASE_URL: &str = "https://dashscope.aliyuncs.com/apps/anthropic";
/// Alibaba Cloud Model Studio (DashScope) Anthropic-compatible international base URL.
pub const DASHSCOPE_INTL_ANTHROPIC_BASE_URL: &str =
    "https://dashscope-intl.aliyuncs.com/apps/anthropic";
/// Volcengine Ark OpenAI-compatible China base URL.
pub const VOLCENGINE_ARK_OPENAI_BASE_URL: &str = "https://ark.cn-beijing.volces.com/api/v3";
/// Volcengine Ark Anthropic-compatible China base URL.
pub const VOLCENGINE_ARK_ANTHROPIC_BASE_URL: &str =
    "https://ark.cn-beijing.volces.com/api/compatible";
/// Alibaba Cloud Model Studio text-to-video API reference.
pub const DASHSCOPE_VIDEO_API_REFERENCE_URL: &str =
    "https://www.alibabacloud.com/help/en/model-studio/text-to-video-api-reference";
/// Alibaba Cloud Model Studio text-to-image API reference.
pub const DASHSCOPE_IMAGE_API_REFERENCE_URL: &str =
    "https://www.alibabacloud.com/help/en/model-studio/text-to-image-api-reference";
/// Alibaba Cloud Model Studio coding-plan Anthropic-compatible base URL.
pub const DASHSCOPE_CODING_ANTHROPIC_BASE_URL: &str =
    "https://coding.dashscope.aliyuncs.com/apps/anthropic";
/// Volcengine Ark coding-plan Anthropic-compatible base URL.
pub const VOLCENGINE_ARK_CODING_ANTHROPIC_BASE_URL: &str =
    "https://ark.cn-beijing.volces.com/api/coding";
/// Alibaba Cloud Model Studio Paraformer speech-recognition documentation URL.
pub const DASHSCOPE_PARAFORMER_STT_DOCS_URL: &str =
    "https://www.alibabacloud.com/help/doc-detail/2869541.html";
/// Qwen Code installation asset origin.
pub const QWEN_CODE_ASSETS_BASE_URL: &str = "https://qwen-code-assets.oss-cn-hangzhou.aliyuncs.com";
/// Alibaba Cloud Model Studio API origin.
pub const DASHSCOPE_API_ORIGIN: &str = "https://dashscope.aliyuncs.com";
/// Volcengine Ark API origin.
pub const VOLCENGINE_ARK_ORIGIN: &str = "https://ark.cn-beijing.volces.com";
/// AWS Bedrock runtime endpoint used by the US West (Oregon) preset.
pub const AWS_BEDROCK_RUNTIME_US_WEST_2_URL: &str =
    "https://bedrock-runtime.us-west-2.amazonaws.com";

/// Whether an upstream base URL's path already carries the API version segment.
///
/// Recognised shapes:
/// - the path ends with `/v1` (`/v1`, `/compatible-mode/v1`, `/openai/v1`);
/// - the path ends with `/v1beta/openai` (Gemini's OpenAI-compatible face);
/// - the final path segment is a bare version token (`/api/v3`, `/v2`,
///   `/api/paas/v4`).
///
/// An empty path, or an opaque operator prefix such as `/dashscope-cn` or
/// `/anthropic`, is not a version prefix: the inbound path must keep its
/// `/v1`, which is what both the OpenAI SDK on a bare host and the Anthropic
/// SDK on a surface prefix do.
#[must_use]
pub fn path_carries_version_prefix(path: &str) -> bool {
    let path = path.trim_end_matches('/');
    if path.is_empty() {
        return false;
    }
    if path == "/v1" || path.ends_with("/v1") {
        return true;
    }
    if path.ends_with("/v1beta/openai") {
        return true;
    }
    let last = path.rsplit('/').next().unwrap_or_default();
    let mut chars = last.chars();
    matches!(chars.next(), Some('v'))
        && chars.clone().count() > 0
        && chars.all(|character| character.is_ascii_digit())
}

/// The path to dial for `inbound_path` when `base_url_path` is the base URL's
/// path component.
///
/// Drops a leading `/v1` only when the base URL already carries a version
/// prefix and the inbound path is exactly `/v1` or starts with `/v1/`;
/// otherwise the inbound path is returned unchanged. The caller still
/// concatenates `base_url + returned path`.
#[must_use]
pub fn upstream_path_without_version_duplication<'a>(
    base_url_path: &str,
    inbound_path: &'a str,
) -> &'a str {
    if path_carries_version_prefix(base_url_path)
        && (inbound_path == "/v1" || inbound_path.starts_with("/v1/"))
    {
        inbound_path.strip_prefix("/v1").unwrap_or(inbound_path)
    } else {
        inbound_path
    }
}

/// All model gateway endpoint constants in stable order.
pub const MODEL_GATEWAY_ENDPOINTS: &[(&str, &str)] = &[
    (
        "DASHSCOPE_COMPATIBLE_BASE_URL",
        DASHSCOPE_COMPATIBLE_BASE_URL,
    ),
    (
        "DASHSCOPE_INTL_COMPATIBLE_BASE_URL",
        DASHSCOPE_INTL_COMPATIBLE_BASE_URL,
    ),
    ("DASHSCOPE_ANTHROPIC_BASE_URL", DASHSCOPE_ANTHROPIC_BASE_URL),
    (
        "DASHSCOPE_INTL_ANTHROPIC_BASE_URL",
        DASHSCOPE_INTL_ANTHROPIC_BASE_URL,
    ),
    (
        "VOLCENGINE_ARK_OPENAI_BASE_URL",
        VOLCENGINE_ARK_OPENAI_BASE_URL,
    ),
    (
        "VOLCENGINE_ARK_ANTHROPIC_BASE_URL",
        VOLCENGINE_ARK_ANTHROPIC_BASE_URL,
    ),
    (
        "DASHSCOPE_VIDEO_API_REFERENCE_URL",
        DASHSCOPE_VIDEO_API_REFERENCE_URL,
    ),
    (
        "DASHSCOPE_IMAGE_API_REFERENCE_URL",
        DASHSCOPE_IMAGE_API_REFERENCE_URL,
    ),
    (
        "DASHSCOPE_CODING_ANTHROPIC_BASE_URL",
        DASHSCOPE_CODING_ANTHROPIC_BASE_URL,
    ),
    (
        "VOLCENGINE_ARK_CODING_ANTHROPIC_BASE_URL",
        VOLCENGINE_ARK_CODING_ANTHROPIC_BASE_URL,
    ),
    (
        "AWS_BEDROCK_RUNTIME_US_WEST_2_URL",
        AWS_BEDROCK_RUNTIME_US_WEST_2_URL,
    ),
    (
        "DASHSCOPE_PARAFORMER_STT_DOCS_URL",
        DASHSCOPE_PARAFORMER_STT_DOCS_URL,
    ),
    ("QWEN_CODE_ASSETS_BASE_URL", QWEN_CODE_ASSETS_BASE_URL),
    ("DASHSCOPE_API_ORIGIN", DASHSCOPE_API_ORIGIN),
    ("VOLCENGINE_ARK_ORIGIN", VOLCENGINE_ARK_ORIGIN),
];

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn recognises_every_published_openai_family_prefix() {
        for path in [
            "/v1",
            "/compatible-mode/v1",
            "/openai/v1",
            "/api/v3",
            "/v2",
            "/api/paas/v4",
            "/v1beta/openai",
        ] {
            assert!(
                path_carries_version_prefix(path),
                "{path} must be a version prefix"
            );
        }
    }

    #[test]
    fn keeps_anthropic_surface_prefixes_and_bare_hosts_out() {
        for path in [
            "",
            "/",
            "/anthropic",
            "/apps/anthropic",
            "/api/anthropic",
            "/step_plan",
            "/dashscope-cn",
        ] {
            assert!(
                !path_carries_version_prefix(path),
                "{path} must not be treated as a version prefix"
            );
        }
    }

    #[test]
    fn drops_the_inbound_v1_only_for_openai_family_bases() {
        assert_eq!(
            "/chat/completions",
            upstream_path_without_version_duplication("/v1", "/v1/chat/completions")
        );
        assert_eq!(
            "/chat/completions",
            upstream_path_without_version_duplication("/api/v3", "/v1/chat/completions")
        );
        assert_eq!(
            "/chat/completions",
            upstream_path_without_version_duplication("/v1beta/openai", "/v1/chat/completions")
        );
        assert_eq!(
            "/responses",
            upstream_path_without_version_duplication("/api/paas/v4", "/v1/responses")
        );
        assert_eq!(
            "/v1/messages",
            upstream_path_without_version_duplication("/anthropic", "/v1/messages")
        );
        assert_eq!(
            "/v1/chat/completions",
            upstream_path_without_version_duplication("", "/v1/chat/completions")
        );
    }

    #[test]
    fn all_endpoints_are_https_and_unique() {
        let mut endpoints = std::collections::BTreeSet::new();
        for (name, endpoint) in MODEL_GATEWAY_ENDPOINTS {
            assert!(endpoint.starts_with("https://"), "{name}");
            assert!(endpoints.insert(*endpoint), "duplicate endpoint for {name}");
        }
    }
}

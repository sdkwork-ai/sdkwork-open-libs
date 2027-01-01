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
];

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn all_endpoints_are_https_and_unique() {
        let mut endpoints = std::collections::BTreeSet::new();
        for (name, endpoint) in MODEL_GATEWAY_ENDPOINTS {
            assert!(endpoint.starts_with("https://"), "{name}");
            assert!(endpoints.insert(*endpoint), "duplicate endpoint for {name}");
        }
    }
}

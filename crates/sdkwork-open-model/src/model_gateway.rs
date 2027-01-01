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
    fn all_endpoints_are_https_and_unique() {
        let mut endpoints = std::collections::BTreeSet::new();
        for (name, endpoint) in MODEL_GATEWAY_ENDPOINTS {
            assert!(endpoint.starts_with("https://"), "{name}");
            assert!(endpoints.insert(*endpoint), "duplicate endpoint for {name}");
        }
    }
}

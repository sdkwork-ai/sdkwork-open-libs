//! Additional model-provider endpoint metadata.
//!
//! Covers DeepSeek, Moonshot, Zhipu, MiniMax, Baidu Qianfan, Hunyuan, and xAI.

/// DeepSeek API origin.
pub const DEEPSEEK_API_ORIGIN: &str = "https://api.deepseek.com";
/// DeepSeek OpenAI-compatible API base URL.
pub const DEEPSEEK_API_BASE_URL: &str = "https://api.deepseek.com/v1";
/// DeepSeek Anthropic-compatible API base URL.
pub const DEEPSEEK_ANTHROPIC_BASE_URL: &str = "https://api.deepseek.com/anthropic";
/// DeepSeek Anthropic-compatible API v1 base URL.
pub const DEEPSEEK_ANTHROPIC_V1_BASE_URL: &str = "https://api.deepseek.com/anthropic/v1";
/// DeepSeek tools API base URL.
pub const DEEPSEEK_TOOLS_API_BASE_URL: &str = "https://api.deepseek.com/v1/tools";
/// DeepSeek web search endpoint.
pub const DEEPSEEK_TOOLS_SEARCH_URL: &str = "https://api.deepseek.com/v1/tools/search";
/// DeepSeek official model listing endpoint.
pub const DEEPSEEK_MODELS_URL: &str = "https://api.deepseek.com/models";
/// Moonshot (Kimi) OpenAI-compatible API base URL.
pub const MOONSHOT_API_BASE_URL: &str = "https://api.moonshot.cn/v1";
/// Moonshot (Kimi) Anthropic-compatible API base URL.
pub const MOONSHOT_ANTHROPIC_BASE_URL: &str = "https://api.moonshot.cn/anthropic";
/// Zhipu AI web origin.
pub const ZHIPU_API_ORIGIN: &str = "https://open.bigmodel.cn";
/// Zhipu AI OpenAI-compatible API base URL.
pub const ZHIPU_OPENAI_BASE_URL: &str = "https://open.bigmodel.cn/api/paas/v4";
/// Zhipu AI Anthropic-compatible API base URL.
pub const ZHIPU_ANTHROPIC_BASE_URL: &str = "https://open.bigmodel.cn/api/anthropic";
/// Zhipu CogVideoX video model reference page.
pub const ZHIPU_COGVIDEOX_MODEL_URL: &str = "https://open.bigmodel.cn/dev/api/videomodel/cogvideox";
/// MiniMax international OpenAI-compatible API base URL.
pub const MINIMAX_API_BASE_URL: &str = "https://api.minimax.io/v1";
/// MiniMax international Anthropic-compatible API base URL.
pub const MINIMAX_ANTHROPIC_BASE_URL: &str = "https://api.minimax.io/anthropic";
/// MiniMax China OpenAI-compatible API base URL.
pub const MINIMAX_CN_API_BASE_URL: &str = "https://api.minimaxi.com/v1";
/// MiniMax China Anthropic-compatible API base URL.
pub const MINIMAX_CN_ANTHROPIC_BASE_URL: &str = "https://api.minimaxi.com/anthropic";
/// xAI (Grok) OpenAI-compatible API base URL.
pub const XAI_API_BASE_URL: &str = "https://api.x.ai/v1";
/// Baidu Qianfan OpenAI-compatible API base URL.
pub const BAIDU_QIANFAN_API_BASE_URL: &str = "https://qianfan.baidubce.com/v2";
/// Baidu Qianfan Anthropic-compatible API base URL.
pub const BAIDU_QIANFAN_ANTHROPIC_BASE_URL: &str = "https://qianfan.baidubce.com/anthropic";
/// Tencent Hunyuan OpenAI-compatible API base URL.
pub const HUNYUAN_API_BASE_URL: &str = "https://api.hunyuan.cloud.tencent.com/v1";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_provider_endpoints_are_https_and_unique() {
        let endpoints = [
            DEEPSEEK_API_ORIGIN,
            DEEPSEEK_API_BASE_URL,
            DEEPSEEK_ANTHROPIC_BASE_URL,
            DEEPSEEK_ANTHROPIC_V1_BASE_URL,
            DEEPSEEK_TOOLS_API_BASE_URL,
            DEEPSEEK_TOOLS_SEARCH_URL,
            DEEPSEEK_MODELS_URL,
            MOONSHOT_API_BASE_URL,
            MOONSHOT_ANTHROPIC_BASE_URL,
            ZHIPU_API_ORIGIN,
            ZHIPU_OPENAI_BASE_URL,
            ZHIPU_ANTHROPIC_BASE_URL,
            ZHIPU_COGVIDEOX_MODEL_URL,
            MINIMAX_API_BASE_URL,
            MINIMAX_ANTHROPIC_BASE_URL,
            MINIMAX_CN_API_BASE_URL,
            MINIMAX_CN_ANTHROPIC_BASE_URL,
            XAI_API_BASE_URL,
            BAIDU_QIANFAN_API_BASE_URL,
            BAIDU_QIANFAN_ANTHROPIC_BASE_URL,
            HUNYUAN_API_BASE_URL,
        ];
        let mut unique = std::collections::BTreeSet::new();
        for endpoint in endpoints {
            assert!(endpoint.starts_with("https://"));
            assert!(unique.insert(endpoint));
        }
    }
}

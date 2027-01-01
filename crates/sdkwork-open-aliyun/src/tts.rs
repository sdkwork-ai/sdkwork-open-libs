//! Alibaba Cloud Intelligent Speech Interaction endpoint metadata.

/// Alibaba Cloud NLS Meta default endpoint.
pub const NLS_META_DEFAULT_ENDPOINT: &str = "https://nls-meta.cn-shanghai.aliyuncs.com";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nls_meta_endpoint_is_https() {
        assert!(NLS_META_DEFAULT_ENDPOINT.starts_with("https://"));
    }
}

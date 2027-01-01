//! Tencent Cloud LKEAP knowledge retrieval request construction and TC3 signing.

use chrono::Utc;
use sdkwork_open_core::{Error, HttpMethod, Result};
use serde_json::{Value, json};

use crate::tc3::sign_request;

/// Tencent Cloud LKEAP default endpoint.
pub const LKEAP_BASE_URL: &str = "https://lkeap.tencentcloudapi.com";
/// Tencent Cloud LKEAP default region.
pub const LKEAP_DEFAULT_REGION: &str = "ap-guangzhou";
/// Tencent Cloud LKEAP API service name.
pub const LKEAP_SERVICE: &str = "lkeap";
/// Tencent Cloud LKEAP API version.
pub const LKEAP_API_VERSION: &str = "2024-05-22";
/// LKEAP retrieval action.
pub const ACTION_RETRIEVE_KNOWLEDGE: &str = "RetrieveKnowledge";

/// Materialized Tencent Cloud LKEAP request.
#[derive(Clone, Debug, PartialEq)]
pub struct TencentLkeapRequest {
    /// HTTP method.
    pub method: HttpMethod,
    /// Absolute request URL.
    pub url: String,
    /// Request headers including TC3 Authorization.
    pub headers: Vec<(String, String)>,
    /// JSON request body.
    pub body: Value,
}

/// Builds the LKEAP hybrid-retrieval request body.
#[must_use]
pub fn retrieval_body(knowledge_base_id: &str, query: &str, top_k: u32) -> Value {
    json!({
        "KnowledgeBaseId": knowledge_base_id,
        "Query": query,
        "RetrievalMethod": "HYBRID",
        "RetrievalSetting": {
            "TopK": top_k,
        },
    })
}

/// Builds and TC3-signs one LKEAP RetrieveKnowledge request.
///
/// # Errors
///
/// Returns an input error when the base URL is not absolute or has no host.
pub fn build_retrieve_request(
    base_url: &str,
    region: &str,
    secret_id: &str,
    secret_key: &str,
    body: Value,
) -> Result<TencentLkeapRequest> {
    let host = url::Url::parse(base_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .filter(|host| !host.is_empty())
        .ok_or_else(|| Error::InvalidInput("Tencent Cloud base URL must include a host".into()))?;
    let body_bytes = serde_json::to_vec(&body)?;
    let now = Utc::now();
    let timestamp = now.timestamp();
    let timestamp_text = timestamp.to_string();
    let date = now.format("%Y-%m-%d").to_string();
    let action = ACTION_RETRIEVE_KNOWLEDGE;
    let signing_headers = vec![
        (
            "Content-Type".to_string(),
            "application/json; charset=utf-8".to_string(),
        ),
        ("Host".to_string(), host.clone()),
        ("X-TC-Action".to_string(), action.to_ascii_lowercase()),
        ("X-TC-Region".to_string(), region.to_ascii_lowercase()),
        ("X-TC-Timestamp".to_string(), timestamp_text.clone()),
        ("X-TC-Version".to_string(), LKEAP_API_VERSION.to_string()),
    ];
    let signed = sign_request(
        LKEAP_SERVICE,
        secret_id,
        secret_key,
        "POST",
        &host,
        "/",
        "",
        &body_bytes,
        timestamp,
        &date,
        &signing_headers,
    );
    let authorization = signed.get("authorization").cloned().unwrap_or_default();
    Ok(TencentLkeapRequest {
        method: HttpMethod::Post,
        url: format!("{}/", base_url.trim_end_matches('/')),
        headers: vec![
            (
                "Content-Type".to_string(),
                "application/json; charset=utf-8".to_string(),
            ),
            ("X-TC-Action".to_string(), action.to_string()),
            ("X-TC-Version".to_string(), LKEAP_API_VERSION.to_string()),
            ("X-TC-Timestamp".to_string(), timestamp_text),
            ("X-TC-Region".to_string(), region.to_string()),
            ("Authorization".to_string(), authorization),
        ],
        body,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn retrieval_body_uses_hybrid_search_and_top_k() {
        let body = retrieval_body("kb-1", "hello", 7);
        assert_eq!(body["KnowledgeBaseId"], "kb-1");
        assert_eq!(body["Query"], "hello");
        assert_eq!(body["RetrievalMethod"], "HYBRID");
        assert_eq!(body["RetrievalSetting"]["TopK"], 7);
    }

    #[test]
    fn builds_signed_lkeap_request_with_expected_headers() {
        let request = build_retrieve_request(
            "https://lkeap.tencentcloudapi.com/",
            "ap-guangzhou",
            "AKIDEXAMPLE",
            "TestSecretKey",
            retrieval_body("kb-1", "hello", 7),
        )
        .expect("request");
        assert_eq!(request.method, HttpMethod::Post);
        assert_eq!(request.url, "https://lkeap.tencentcloudapi.com/");
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-TC-Action" && value == "RetrieveKnowledge")
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-TC-Version" && value == LKEAP_API_VERSION)
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "X-TC-Region" && value == "ap-guangzhou")
        );
        let authorization = request
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .map(|(_, value)| value.as_str())
            .expect("authorization");
        assert!(authorization.starts_with("TC3-HMAC-SHA256 Credential=AKIDEXAMPLE/"));
        assert!(authorization.contains(
            "SignedHeaders=content-type;host;x-tc-action;x-tc-region;x-tc-timestamp;x-tc-version"
        ));
        assert_eq!(request.body["RetrievalSetting"]["TopK"], 7);
    }
}

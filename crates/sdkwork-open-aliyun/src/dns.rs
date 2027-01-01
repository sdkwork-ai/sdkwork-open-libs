//! Alibaba Cloud DNS (Alidns) RPC request metadata and signatures.

use crate::AliyunCredentials;

/// Default Alibaba Cloud DNS API base URL.
pub const ALIDNS_DEFAULT_BASE_URL: &str = "https://alidns.aliyuncs.com";
/// Alibaba Cloud DNS API version.
pub const ALIDNS_API_VERSION: &str = "2015-01-09";
/// DNS record listing action.
pub const ACTION_DESCRIBE_DOMAIN_RECORDS: &str = "DescribeDomainRecords";
/// DNS record add action.
pub const ACTION_ADD_DOMAIN_RECORD: &str = "AddDomainRecord";
/// DNS record update action.
pub const ACTION_UPDATE_DOMAIN_RECORD: &str = "UpdateDomainRecord";
/// DNS record delete action.
pub const ACTION_DELETE_DOMAIN_RECORD: &str = "DeleteDomainRecord";
/// DNS record status action.
pub const ACTION_SET_DOMAIN_RECORD_STATUS: &str = "SetDomainRecordStatus";

/// Percent-encodes one Alibaba Cloud RPC component.
#[must_use]
pub fn percent_encode(value: &str) -> String {
    crate::percent(value)
}

/// Signs one Alibaba Cloud RPC string-to-sign with HMAC-SHA1.
#[must_use]
pub fn sign_hmac_sha1(access_key_secret: &str, message: &[u8]) -> String {
    crate::hmac_sha1_base64(format!("{access_key_secret}&").as_bytes(), message)
}

/// Builds a signed Alidns GET URL for one action and parameter set.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn build_request_url(
    base_url: &str,
    credentials: &AliyunCredentials,
    action: &str,
    params: &[(&str, &str)],
    timestamp: &str,
    nonce: &str,
) -> String {
    let params = params
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect::<Vec<_>>();
    crate::signed_rpc_get_url(
        base_url,
        ALIDNS_API_VERSION,
        credentials,
        action,
        &params,
        timestamp,
        nonce,
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn builds_signed_alidns_url_with_action_and_stable_query() {
        let credentials = AliyunCredentials::new("testid", "testsecret");
        let url = build_request_url(
            ALIDNS_DEFAULT_BASE_URL,
            &credentials,
            ACTION_DESCRIBE_DOMAIN_RECORDS,
            &[("DomainName", "example.com")],
            "2026-11-26T02:00:00Z",
            "fixednonce",
        );
        assert!(url.starts_with("https://alidns.aliyuncs.com/?"));
        assert!(url.contains("Action=DescribeDomainRecords"));
        assert!(url.contains("Version=2015-01-09"));
        assert!(url.contains("SignatureMethod=HMAC-SHA1"));
        assert!(url.contains("Signature="));
    }
}

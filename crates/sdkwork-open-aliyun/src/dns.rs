//! Alibaba Cloud DNS (Alidns) RPC request metadata, signatures, and response envelopes.

use serde::Deserialize;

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

/// Alibaba Cloud DNS response envelope.
#[derive(Debug, Deserialize)]
pub struct AliyunDnsResponse {
    /// Identifier of a record created by a write action.
    #[serde(rename = "RecordId", default)]
    pub record_id: Option<String>,
    /// The page body of a `DescribeDomainRecords` call; absent on every write.
    #[serde(rename = "DomainRecords", default)]
    pub domain_records: Option<AliyunDnsRecordsPage>,
}

/// One page of Alibaba Cloud DNS record rows.
#[derive(Debug, Default, Deserialize)]
pub struct AliyunDnsRecordsPage {
    /// Record rows in vendor order.
    #[serde(rename = "Record", default)]
    pub records: Vec<AliyunDnsRecord>,
}

/// One Alibaba Cloud DNS record row.
#[derive(Debug, Deserialize)]
pub struct AliyunDnsRecord {
    /// Provider-assigned record identifier.
    #[serde(rename = "RecordId", default)]
    pub record_id: Option<String>,
    /// Zone-relative owner (`RR`).
    #[serde(rename = "RR", default)]
    pub rr: Option<String>,
    /// Record type.
    #[serde(rename = "Type", default)]
    pub record_type: Option<String>,
    /// Record value.
    #[serde(rename = "Value", default)]
    pub value: Option<String>,
    /// TTL in seconds.
    #[serde(rename = "TTL", default)]
    pub ttl: Option<i64>,
    /// Priority for record types that carry one (`MX`, `SRV`).
    #[serde(rename = "Priority", default)]
    pub priority: Option<i64>,
    /// Resolution line the record answers on.
    #[serde(rename = "Line", default)]
    pub line: Option<String>,
}

/// Alibaba Cloud DNS error envelope.
#[derive(Debug, Deserialize)]
pub struct AliyunDnsErrorEnvelope {
    /// Vendor error code.
    #[serde(rename = "Code", default)]
    pub code: String,
    /// Vendor error message.
    #[serde(rename = "Message", default)]
    pub message: String,
}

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
    fn parses_dns_list_write_and_error_envelopes() -> Result<(), serde_json::Error> {
        let list: AliyunDnsResponse = serde_json::from_str(
            r#"{"DomainRecords":{"Record":[{"RecordId":"r-1","RR":"www","Type":"A","Value":"203.0.113.10","TTL":600,"Priority":10,"Line":"default"}]}}"#,
        )?;
        let page = list.domain_records.unwrap_or_default();
        assert_eq!(page.records.len(), 1);
        let record = &page.records[0];
        assert_eq!(record.record_id.as_deref(), Some("r-1"));
        assert_eq!(record.rr.as_deref(), Some("www"));
        assert_eq!(record.record_type.as_deref(), Some("A"));
        assert_eq!(record.value.as_deref(), Some("203.0.113.10"));
        assert_eq!(record.ttl, Some(600));
        assert_eq!(record.priority, Some(10));
        assert_eq!(record.line.as_deref(), Some("default"));

        let write: AliyunDnsResponse = serde_json::from_str(r#"{"RecordId":"r-2"}"#)?;
        assert_eq!(write.record_id.as_deref(), Some("r-2"));
        assert!(write.domain_records.is_none());

        let error: AliyunDnsErrorEnvelope =
            serde_json::from_str(r#"{"Code":"DomainRecordDuplicate","Message":"duplicate"}"#)?;
        assert_eq!(error.code, "DomainRecordDuplicate");
        assert_eq!(error.message, "duplicate");
        Ok(())
    }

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

//! DNSPod form-encoded API v4 endpoint, form fields, and response schemas.

use serde::Deserialize;

/// DNSPod API base URL.
pub const DNSPOD_DEFAULT_BASE_URL: &str = "https://dnsapi.cn";
/// DNSPod success status code (`1`).
pub const DNSPOD_SUCCESS_CODE: &str = "1";
/// DNSPod default resolution line id.
pub const DNSPOD_DEFAULT_LINE_ID: &str = "0";
/// Default TTL used when a record write names none.
pub const DNSPOD_DEFAULT_TTL: &str = "600";
/// Query parameter that selects the language of vendor error messages.
pub const DNSPOD_ERROR_LANGUAGE_PARAMETER: &str = "lang";
/// Vendor error-message language requested by SDKWork.
pub const DNSPOD_ERROR_LANGUAGE: &str = "cn";
/// Maximum rows requested for one `Record.List` page.
pub const DNSPOD_RECORD_PAGE_ROWS: usize = 3_000;
/// Fail-loud bound for a single zone's DNS record inventory.
pub const DNSPOD_RECORD_INVENTORY_LIMIT: usize = 5_000;
/// Short TXT TTL used for DNS-01 challenge records.
pub const DNSPOD_CHALLENGE_TTL_SECONDS: u32 = 600;

/// DNSPod action that probes a zone.
pub const ACTION_DOMAIN_INFO: &str = "Domain.Info";
/// DNSPod action that lists DNS records.
pub const ACTION_RECORD_LIST: &str = "Record.List";
/// DNSPod action that creates a DNS record.
pub const ACTION_RECORD_CREATE: &str = "Record.Create";
/// DNSPod action that replaces a DNS record in place.
pub const ACTION_RECORD_MODIFY: &str = "Record.Modify";
/// DNSPod action that removes a DNS record.
pub const ACTION_RECORD_REMOVE: &str = "Record.Remove";
/// DNSPod action that enables or disables a DNS record.
pub const ACTION_RECORD_STATUS: &str = "Record.Status";

/// Builds one DNSPod action URL from the base URL.
#[must_use]
pub fn endpoint(base_url: &str, action: &str) -> String {
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        action.trim_start_matches('/')
    )
}

/// Joins the DNSPod login id and API token in the API's `<id>,<token>` form.
#[must_use]
pub fn login_token(login_id: &str, api_token: &str) -> String {
    format!("{login_id},{api_token}")
}

/// Form fields every DNSPod API request carries besides `login_token`.
#[must_use]
pub fn common_request_fields() -> [(&'static str, &'static str); 3] {
    [
        ("format", "json"),
        (DNSPOD_ERROR_LANGUAGE_PARAMETER, DNSPOD_ERROR_LANGUAGE),
        ("error_on_empty", "no"),
    ]
}

/// DNSPod response envelope.
#[derive(Debug, Deserialize)]
pub struct DnspodResponse {
    /// Vendor status envelope.
    pub status: DnspodStatus,
    /// Single record row returned by create/modify.
    #[serde(default)]
    pub record: Option<DnspodRecord>,
    /// Rows returned by `Record.List`.
    #[serde(default)]
    pub records: Vec<DnspodListRecord>,
}

impl DnspodResponse {
    /// Returns whether the vendor status code is the success code `1`.
    #[must_use]
    pub fn is_success(&self) -> bool {
        self.status.code == DNSPOD_SUCCESS_CODE
    }
}

/// Vendor status envelope.
#[derive(Debug, Deserialize)]
pub struct DnspodStatus {
    /// Vendor status code as a string (`1` on success).
    pub code: String,
    /// Vendor status message.
    #[serde(default)]
    pub message: String,
}

/// Record row returned by a create or modify action.
#[derive(Debug, Deserialize)]
pub struct DnspodRecord {
    /// Provider record identifier.
    pub id: String,
}

/// Numeric TTL or MX priority that DNSPod may answer as JSON number or string.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum DnspodNumber {
    /// Numeric JSON value.
    Number(i64),
    /// String-encoded numeric value.
    Text(String),
}

impl DnspodNumber {
    /// Parses the number regardless of its JSON spelling.
    #[must_use]
    pub fn value(&self) -> Option<i64> {
        match self {
            Self::Number(value) => Some(*value),
            Self::Text(text) => text.trim().parse().ok(),
        }
    }
}

/// One row of a `Record.List` response.
#[derive(Debug, Deserialize)]
pub struct DnspodListRecord {
    /// Provider record identifier.
    #[serde(default)]
    pub id: Option<String>,
    /// Zone-relative record owner.
    #[serde(default)]
    pub name: Option<String>,
    /// Record content.
    #[serde(default)]
    pub value: Option<String>,
    /// Record type (`TXT`, `A`, ...).
    #[serde(rename = "type", default)]
    pub record_type: Option<String>,
    /// Record TTL in seconds, answered as number or string.
    #[serde(default)]
    pub ttl: Option<DnspodNumber>,
    /// MX priority, answered as number or string.
    #[serde(default)]
    pub mx: Option<DnspodNumber>,
    /// Resolution line name.
    #[serde(default)]
    pub line: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn endpoint_and_common_fields_match_the_form_api() {
        assert_eq!(
            endpoint("https://dnsapi.test/", ACTION_RECORD_LIST),
            "https://dnsapi.test/Record.List"
        );
        assert_eq!(login_token("12345", "token"), "12345,token");
        assert_eq!(
            common_request_fields(),
            [("format", "json"), ("lang", "cn"), ("error_on_empty", "no")]
        );
        assert_eq!(DNSPOD_DEFAULT_LINE_ID, "0");
        assert_eq!(DNSPOD_DEFAULT_TTL, "600");
    }

    #[test]
    fn response_accepts_string_numbers_and_reports_success()
    -> Result<(), Box<dyn std::error::Error>> {
        let response: DnspodResponse = serde_json::from_value(json!({
            "status": {"code": "1", "message": "Action completed"},
            "records": [{"id": "1", "name": "www", "value": "v", "type": "TXT", "ttl": "600", "mx": 10, "line": "默认"}]
        }))?;
        assert!(response.is_success());
        assert_eq!(response.records.len(), 1);
        assert_eq!(response.records[0].record_type.as_deref(), Some("TXT"));
        assert_eq!(
            response.records[0]
                .ttl
                .as_ref()
                .and_then(DnspodNumber::value),
            Some(600)
        );
        assert_eq!(
            response.records[0]
                .mx
                .as_ref()
                .and_then(DnspodNumber::value),
            Some(10)
        );
        let failure: DnspodResponse = serde_json::from_value(json!({
            "status": {"code": "-1", "message": "login failed"}
        }))?;
        assert!(!failure.is_success());
        assert_eq!(failure.status.message, "login failed");
        Ok(())
    }
}

//! Alibaba Cloud ACS V3 request signing.

use std::collections::BTreeMap;

use hmac::{Hmac, Mac as _};
use sha2::{Digest as _, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// Alibaba Cloud ACS V3 credentials.
#[derive(Clone, PartialEq, Eq)]
pub struct AliCloudCredentials {
    /// AccessKey id.
    pub access_key_id: String,
    /// AccessKey secret.
    pub access_key_secret: String,
}

impl AliCloudCredentials {
    /// Creates ACS V3 credentials.
    #[must_use]
    pub fn new(access_key_id: impl Into<String>, access_key_secret: impl Into<String>) -> Self {
        Self {
            access_key_id: access_key_id.into(),
            access_key_secret: access_key_secret.into(),
        }
    }
}

impl std::fmt::Debug for AliCloudCredentials {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AliCloudCredentials")
            .field("access_key_id", &self.access_key_id)
            .field("access_key_secret", &"[REDACTED]")
            .finish()
    }
}

/// Signed request components produced by [`sign`].
#[derive(Debug, Clone)]
pub struct SignedRequest {
    /// Authorization header value.
    pub authorization: String,
    /// x-acs-date header value.
    pub date: String,
}

/// Builds the canonical query string from sorted key/value pairs.
#[must_use]
pub fn canonical_query_string(query: &[(&str, &str)]) -> String {
    let mut pairs: Vec<(String, String)> = query
        .iter()
        .map(|(key, value)| (percent_encode(key), percent_encode(value)))
        .collect();
    pairs.sort();
    pairs
        .into_iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

fn canonical_headers(headers: &BTreeMap<String, String>) -> (String, String) {
    let mut canonical = String::new();
    let mut signed = String::new();
    for (index, (name, value)) in headers.iter().enumerate() {
        if index > 0 {
            canonical.push('\n');
            signed.push(';');
        }
        canonical.push_str(name);
        canonical.push(':');
        canonical.push_str(value.trim());
        signed.push_str(name);
    }
    (canonical, signed)
}

/// Computes the ACS V3 signature for request parameters.
#[must_use]
pub fn sign(
    credentials: &AliCloudCredentials,
    method: &str,
    canonical_uri: &str,
    query: &[(&str, &str)],
    headers: &BTreeMap<String, String>,
    body: &[u8],
) -> SignedRequest {
    let date = chrono_iso8601_utc();
    let hashed_payload = hex::encode(Sha256::digest(body));
    let canonical_query = canonical_query_string(query);
    let (canonical_headers, signed_headers) = canonical_headers(headers);
    let canonical_request = format!(
        "{method}\n{canonical_uri}\n{canonical_query}\n{canonical_headers}\n{signed_headers}\n{hashed_payload}"
    );
    let canonical_request_hash = hex::encode(Sha256::digest(canonical_request.as_bytes()));
    let string_to_sign = format!("ACS3-HMAC-SHA256\n{date}\n{canonical_request_hash}");
    let signature = match HmacSha256::new_from_slice(credentials.access_key_secret.as_bytes()) {
        Ok(mut mac) => {
            mac.update(string_to_sign.as_bytes());
            hex::encode(mac.finalize().into_bytes())
        }
        Err(_) => String::new(),
    };
    let authorization = format!(
        "ACS3-HMAC-SHA256 Credential={},SignedHeaders={},Signature={}",
        credentials.access_key_id, signed_headers, signature
    );
    SignedRequest {
        authorization,
        date,
    }
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn chrono_iso8601_utc() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    epoch_to_iso8601_utc(now.as_secs())
}

/// Converts Unix epoch seconds to an ISO 8601 UTC timestamp.
#[must_use]
pub fn epoch_to_iso8601_utc(epoch_seconds: u64) -> String {
    let days_since_epoch = (epoch_seconds / 86400) as i64;
    let seconds_of_day = epoch_seconds % 86400;
    let hour = seconds_of_day / 3600;
    let minute = (seconds_of_day % 3600) / 60;
    let second = seconds_of_day % 60;
    let (year, month, day) = civil_from_days(days_since_epoch);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 146096;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

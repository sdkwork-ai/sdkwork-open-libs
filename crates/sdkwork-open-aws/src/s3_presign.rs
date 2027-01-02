//! AWS Signature Version 4 presigned-URL helpers for S3-compatible object storage.

use std::collections::BTreeMap;
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use sha2::{Digest as _, Sha256};

use crate::{AwsCredentials, hmac_sha256, percent};

/// Inputs for one S3 SigV4 presigned URL.
pub struct S3PresignRequest<'a> {
    /// Provider endpoint, for example `https://s3.us-east-1.amazonaws.com`.
    pub endpoint: &'a str,
    /// Bucket name.
    pub bucket: &'a str,
    /// Object key relative to the bucket.
    pub object_key: &'a str,
    /// Signing region.
    pub region: &'a str,
    /// Access key, secret key, and optional session token.
    pub credentials: &'a AwsCredentials,
    /// Presigned URL lifetime in seconds.
    pub expires_in_seconds: u32,
    /// HTTP method the presigned URL is bound to (`GET`, `PUT`, ...).
    pub method: &'a str,
    /// Additional request headers the caller will send and sign.
    pub extra_signed_headers: &'a BTreeMap<String, String>,
}

/// Builds an S3 SigV4 presigned URL using the current system time.
#[must_use]
pub fn presign_s3_url(request: &S3PresignRequest<'_>) -> String {
    presign_s3_url_at(request, SystemTime::now())
}

/// Builds an S3 SigV4 presigned URL at an explicit time.
#[must_use]
pub fn presign_s3_url_at(request: &S3PresignRequest<'_>, now: SystemTime) -> String {
    let host = extract_host(request.endpoint);
    let canonical_uri = build_canonical_uri(request.bucket, request.object_key);
    let (timestamp, date) = format_sigv4_timestamp(now);
    let scope = format!("{date}/{}/s3/aws4_request", request.region);
    let mut params: Vec<(String, String)> = vec![
        ("X-Amz-Algorithm".into(), "AWS4-HMAC-SHA256".into()),
        (
            "X-Amz-Credential".into(),
            format!("{}/{scope}", request.credentials.access_key_id),
        ),
        ("X-Amz-Date".into(), timestamp.clone()),
        (
            "X-Amz-Expires".into(),
            request.expires_in_seconds.to_string(),
        ),
    ];
    if let Some(token) = &request.credentials.session_token {
        params.push(("X-Amz-Security-Token".into(), token.clone()));
    }
    let mut signed_header_entries: Vec<(String, String)> = request
        .extra_signed_headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    signed_header_entries.push(("host".into(), host));
    signed_header_entries.sort_by(|left, right| left.0.cmp(&right.0));
    let canonical_headers = signed_header_entries
        .iter()
        .map(|(name, value)| format!("{name}:{value}\n"))
        .collect::<String>();
    let signed_headers = signed_header_entries
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(";");
    params.push(("X-Amz-SignedHeaders".into(), signed_headers.clone()));
    params.sort_by(|left, right| left.0.cmp(&right.0));
    let canonical_query_string = params
        .iter()
        .map(|(key, value)| format!("{}={}", percent(key), percent(value)))
        .collect::<Vec<_>>()
        .join("&");
    let canonical_request = format!(
        "{}\n{canonical_uri}\n{canonical_query_string}\n{canonical_headers}\n{signed_headers}\nUNSIGNED-PAYLOAD",
        request.method
    );
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{timestamp}\n{scope}\n{}",
        hex::encode(Sha256::digest(canonical_request.as_bytes()))
    );
    let k_date = hmac_sha256(
        format!("AWS4{}", request.credentials.secret_access_key).as_bytes(),
        date.as_bytes(),
    );
    let k_region = hmac_sha256(&k_date, request.region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));
    let base = request.endpoint.trim_end_matches('/');
    format!("{base}{canonical_uri}?{canonical_query_string}&X-Amz-Signature={signature}")
}

fn build_canonical_uri(bucket: &str, object_key: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !bucket.is_empty() {
        parts.push(percent(bucket));
    }
    for segment in object_key.split('/') {
        if !segment.is_empty() {
            parts.push(percent(segment));
        }
    }
    format!("/{}", parts.join("/"))
}

fn extract_host(endpoint: &str) -> String {
    let stripped = endpoint
        .strip_prefix("https://")
        .or_else(|| endpoint.strip_prefix("http://"))
        .unwrap_or(endpoint);
    stripped
        .split('/')
        .next()
        .filter(|value| !value.is_empty())
        .unwrap_or(stripped)
        .to_owned()
}

fn format_sigv4_timestamp(now: SystemTime) -> (String, String) {
    let moment: DateTime<Utc> = now.into();
    (
        moment.format("%Y%m%dT%H%M%SZ").to_string(),
        moment.format("%Y%m%d").to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    fn credentials() -> AwsCredentials {
        AwsCredentials::new("AKIDEXAMPLE", "SECRETKEY")
    }

    #[test]
    fn percent_and_host_helpers_follow_sigv4_rules() {
        assert_eq!(percent("abcXYZ09-._~"), "abcXYZ09-._~");
        assert_eq!(percent("/"), "%2F");
        assert_eq!(percent(":"), "%3A");
        assert_eq!(percent(" "), "%20");
        assert_eq!(
            extract_host("https://tos.volcengine.local"),
            "tos.volcengine.local"
        );
        assert_eq!(
            extract_host("http://s3.example.com:9000/path"),
            "s3.example.com:9000"
        );
        assert_eq!(extract_host("example.com"), "example.com");
    }

    #[test]
    fn presigns_put_and_get_with_expected_query_and_headers() {
        let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let mut headers = BTreeMap::new();
        headers.insert("content-type".to_owned(), "video/mp4".to_owned());
        let credentials = credentials();
        let put = presign_s3_url_at(
            &S3PresignRequest {
                endpoint: "https://s3.example.test",
                bucket: "media",
                object_key: "tenant/demo.mp4",
                region: "us-east-1",
                credentials: &credentials,
                expires_in_seconds: 900,
                method: "PUT",
                extra_signed_headers: &headers,
            },
            now,
        );
        assert!(put.starts_with("https://s3.example.test/media/tenant/demo.mp4?"));
        assert!(put.contains("X-Amz-Algorithm=AWS4-HMAC-SHA256"));
        assert!(put.contains("X-Amz-Date=20231114T221320Z"));
        assert!(put.contains("X-Amz-Expires=900"));
        assert!(put.contains("X-Amz-SignedHeaders=content-type%3Bhost"));
        assert!(put.contains("&X-Amz-Signature="));
        let empty = BTreeMap::new();
        let get = presign_s3_url_at(
            &S3PresignRequest {
                endpoint: "https://s3.example.test/",
                bucket: "media",
                object_key: "tenant/demo.mp4",
                region: "us-east-1",
                credentials: &credentials,
                expires_in_seconds: 900,
                method: "GET",
                extra_signed_headers: &empty,
            },
            now,
        );
        assert!(get.contains("X-Amz-SignedHeaders=host"));
        assert_ne!(put, get);
    }

    #[test]
    fn session_token_is_part_of_the_presigned_query() {
        let credentials = credentials().with_session_token("TOKEN123");
        let empty = BTreeMap::new();
        let url = presign_s3_url_at(
            &S3PresignRequest {
                endpoint: "https://s3.example.test",
                bucket: "media",
                object_key: "a.txt",
                region: "us-east-1",
                credentials: &credentials,
                expires_in_seconds: 60,
                method: "GET",
                extra_signed_headers: &empty,
            },
            UNIX_EPOCH + Duration::from_secs(1_700_000_000),
        );
        assert!(url.contains("X-Amz-Security-Token=TOKEN123"));
    }
}

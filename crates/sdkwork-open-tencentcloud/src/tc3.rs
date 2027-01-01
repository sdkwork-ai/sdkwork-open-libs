//! Tencent Cloud TC3 request signing.

use std::collections::BTreeMap;

use hmac::{Hmac, Mac as _};
use sha2::{Digest as _, Sha256};

type HmacSha256 = Hmac<Sha256>;

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let Ok(mut mac) = HmacSha256::new_from_slice(key) else {
        return Vec::new();
    };
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// Signs one Tencent Cloud TC3 request and returns the signed headers.
///
/// `date` is the UTC `YYYY-MM-DD` portion of the request timestamp and must be
/// supplied by the caller so retries and deterministic tests do not depend on
/// the host clock.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn sign_request(
    service: &str,
    secret_id: &str,
    secret_key: &str,
    method: &str,
    host: &str,
    path: &str,
    query: &str,
    payload: &[u8],
    timestamp: i64,
    date: &str,
    extra_headers: &[(String, String)],
) -> BTreeMap<String, String> {
    let payload_hash = hex::encode(Sha256::digest(payload));
    let content_type = extra_headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        .map(|(_, value)| value.clone())
        .unwrap_or_else(|| "application/json; charset=utf-8".to_string());
    let mut canonical_header_map = BTreeMap::new();
    canonical_header_map.insert("content-type".to_string(), content_type.clone());
    canonical_header_map.insert("host".to_string(), host.to_string());
    for (name, value) in extra_headers {
        let lower = name.to_ascii_lowercase();
        if lower.starts_with("x-tc-") {
            canonical_header_map.insert(lower, value.trim().to_string());
        }
    }
    let canonical_headers = canonical_header_map
        .iter()
        .map(|(name, value)| format!("{name}:{value}\n"))
        .collect::<String>();
    let signed_headers = canonical_header_map
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join(";");
    let canonical_request =
        format!("{method}\n{path}\n{query}\n{canonical_headers}\n{signed_headers}\n{payload_hash}");
    let scope = format!("{date}/{service}/tc3_request");
    let string_to_sign = format!(
        "TC3-HMAC-SHA256\n{timestamp}\n{scope}\n{}",
        hex::encode(Sha256::digest(canonical_request.as_bytes()))
    );
    let secret_date = hmac_sha256(format!("TC3{secret_key}").as_bytes(), date.as_bytes());
    let secret_service = hmac_sha256(&secret_date, service.as_bytes());
    let secret_signing = hmac_sha256(&secret_service, b"tc3_request");
    let signature = hex::encode(hmac_sha256(&secret_signing, string_to_sign.as_bytes()));
    let mut headers = BTreeMap::new();
    headers.insert(
        "authorization".to_string(),
        format!(
            "TC3-HMAC-SHA256 Credential={secret_id}/{scope}, SignedHeaders={signed_headers}, Signature={signature}"
        ),
    );
    headers.insert("content-type".to_string(), content_type);
    headers.insert("host".to_string(), host.to_string());
    headers.insert("x-tc-timestamp".to_string(), timestamp.to_string());
    headers
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::sign_request;

    #[test]
    fn signs_with_tc3_and_canonicalizes_headers() {
        let headers = sign_request(
            "trtc",
            "secret-id",
            "secret-key",
            "POST",
            "trtc.tencentcloudapi.com",
            "/",
            "",
            b"{}",
            1_700_000_000,
            "2023-11-14",
            &[
                ("X-TC-Action".to_string(), "DescribeRoomInfo".to_string()),
                ("X-TC-Timestamp".to_string(), "1700000000".to_string()),
            ],
        );
        let authorization = headers.get("authorization").expect("authorization");
        assert!(
            authorization
                .starts_with("TC3-HMAC-SHA256 Credential=secret-id/2023-11-14/trtc/tc3_request,")
        );
        assert!(
            authorization.contains("SignedHeaders=content-type;host;x-tc-action;x-tc-timestamp")
        );
        assert_eq!(
            headers.get("x-tc-timestamp").map(String::as_str),
            Some("1700000000")
        );
    }
}

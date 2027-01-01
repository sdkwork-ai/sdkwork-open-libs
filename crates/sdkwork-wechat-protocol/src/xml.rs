//! Flat XML helpers for WeChat callback messages and legacy payment APIv2 envelopes.

use std::collections::BTreeMap;

use crate::error::{Error, Result};

/// Escapes text for an XML element.
#[must_use]
pub fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Builds a flat XML document with CDATA values.
#[must_use]
pub fn build_flat_xml(fields: &[(&str, String)]) -> String {
    let mut xml = String::from("<xml>");
    for (key, value) in fields {
        xml.push_str(&format!("<{key}><![CDATA[{value}]]></{key}>"));
    }
    xml.push_str("</xml>");
    xml
}

/// Parses a flat `<xml><key>value</key></xml>` document.
///
/// Nested markup is not part of WeChat callback or APIv2 envelopes; the parser therefore
/// accepts only leaf text/CDATA values and ignores an empty root element.
///
/// # Errors
///
/// Returns [`Error::InvalidResponse`] for an unclosed tag or CDATA section.
pub fn parse_flat_xml(xml: &str) -> Result<BTreeMap<String, String>> {
    let mut fields = BTreeMap::new();
    let mut text = xml.trim();
    if let Some(inner) = text.strip_prefix("<xml>") {
        text = inner.strip_suffix("</xml>").unwrap_or(inner);
    }
    let mut cursor = 0usize;
    while let Some(open_rel) = text[cursor..].find('<') {
        let open = cursor + open_rel;
        let Some(close_rel) = text[open..].find('>') else {
            return Err(Error::InvalidResponse("unclosed XML tag".to_string()));
        };
        let close = open + close_rel;
        let tag = text[open + 1..close].trim();
        cursor = close + 1;
        if tag.starts_with('!') || tag.starts_with('?') || tag.ends_with('/') {
            continue;
        }
        if tag.starts_with('/') {
            continue;
        }
        let name = tag.split_whitespace().next().unwrap_or_default();
        if name.is_empty() {
            return Err(Error::InvalidResponse("empty XML tag name".to_string()));
        }
        let closing = format!("</{name}>");
        let Some(end_rel) = text[cursor..].find(&closing) else {
            return Err(Error::InvalidResponse(format!(
                "unclosed XML element {name}"
            )));
        };
        let raw = &text[cursor..cursor + end_rel];
        let value = if let Some(rest) = raw.strip_prefix("<![CDATA[") {
            let Some(cdata_end) = rest.find("]]>") else {
                return Err(Error::InvalidResponse("unclosed CDATA section".to_string()));
            };
            rest[..cdata_end].to_string()
        } else {
            unescape_xml(raw.trim())
        };
        if !value.is_empty() {
            fields.insert(name.to_string(), value);
        }
        cursor += end_rel + closing.len();
    }
    Ok(fields)
}

fn unescape_xml(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cdata_and_plain_values() {
        let xml = "<xml><ToUserName><![CDATA[gh_demo]]></ToUserName><CreateTime>1700000000</CreateTime></xml>";
        let fields = parse_flat_xml(xml);
        assert!(fields.is_ok());
        if let Ok(fields) = fields {
            assert_eq!(
                fields.get("ToUserName").map(String::as_str),
                Some("gh_demo")
            );
            assert_eq!(
                fields.get("CreateTime").map(String::as_str),
                Some("1700000000")
            );
        }
    }

    #[test]
    fn rejects_unclosed_element() {
        assert!(parse_flat_xml("<xml><Encrypt>abc</xml>").is_err());
    }

    #[test]
    fn builds_cdata_xml() {
        let xml = build_flat_xml(&[("A", "x<y".to_string())]);
        assert_eq!(xml, "<xml><A><![CDATA[x<y]]></A></xml>");
    }
}

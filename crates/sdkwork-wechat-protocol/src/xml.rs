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

/// Extracts one leaf element's text with a hard decoded-value size bound.
///
/// Only a literal `<tag>...</tag>` pair is recognized; CDATA and the five predefined
/// XML entities are decoded. A decoded value that exceeds `max_value_bytes` or still
/// contains `<` is rejected so hostile markup cannot pass the bound check.
///
/// # Errors
///
/// Returns [`Error::InvalidResponse`] when the element is unclosed or its value is out of bounds.
pub fn extract_bounded_xml_tag(
    xml: &str,
    tag: &str,
    max_value_bytes: usize,
) -> Result<Option<String>> {
    let opening = format!("<{tag}>");
    let Some(open) = xml.find(&opening) else {
        return Ok(None);
    };
    let value_start = open + opening.len();
    let closing = format!("</{tag}>");
    let Some(close) = xml[value_start..].find(&closing) else {
        return Err(Error::InvalidResponse(format!(
            "{tag} element is not closed"
        )));
    };
    let raw = &xml[value_start..value_start + close];
    let value = decode_leaf_text(raw);
    if value.len() > max_value_bytes || value.contains('<') {
        return Err(Error::InvalidResponse(format!(
            "{tag} value is out of bounds"
        )));
    }
    Ok(Some(value))
}

fn decode_leaf_text(raw: &str) -> String {
    let inner = raw
        .strip_prefix("<![CDATA[")
        .and_then(|value| value.strip_suffix("]]>"));
    let value = match inner {
        Some(cdata) => cdata.to_string(),
        None => unescape_xml(raw.trim()),
    };
    value.trim().to_string()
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

    #[test]
    fn extracts_bounded_leaf_values_and_rejects_markup() {
        assert_eq!(
            extract_bounded_xml_tag("<xml><A><![CDATA[x]]></A><B>&amp;ok</B></xml>", "A", 16)
                .ok()
                .flatten()
                .as_deref(),
            Some("x")
        );
        assert_eq!(
            extract_bounded_xml_tag("<xml><B>&amp;ok</B></xml>", "B", 16)
                .ok()
                .flatten()
                .as_deref(),
            Some("&ok")
        );
        assert_eq!(
            extract_bounded_xml_tag("<xml><A>x</A></xml>", "Missing", 16)
                .ok()
                .flatten(),
            None
        );
        assert!(extract_bounded_xml_tag("<xml><A>unclosed</xml>", "A", 16).is_err());
        assert!(extract_bounded_xml_tag("<xml><A>too-long</A></xml>", "A", 3).is_err());
        assert!(extract_bounded_xml_tag("<xml><A>te<xt></A></xml>", "A", 16).is_err());
    }
}

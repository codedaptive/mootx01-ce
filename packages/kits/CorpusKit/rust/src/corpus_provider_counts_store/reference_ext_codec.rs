// reference_ext_codec.rs: the reference row `ext` format shared by its writer and reader: the subsumed marker and the growth-term encode and decode.

pub(super) const SUBSUMED_REFERENCE_EXT: &[u8] = br#"{"kind":"subsumed"}"#;

pub(super) fn growth_reference_ext(terms: &[String]) -> Option<Vec<u8>> {
    let sorted: std::collections::BTreeSet<_> = terms
        .iter()
        .filter(|term| {
            term.len() == 64
                && term
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
        .cloned()
        .collect();
    if sorted.is_empty() {
        return None;
    }
    let body = sorted
        .iter()
        .map(|term| format!("\"{term}\""))
        .collect::<Vec<_>>()
        .join(",");
    Some(format!("{{\"kind\":\"growth\",\"terms\":[{body}]}}").into_bytes())
}

pub(super) fn decode_reference_ext(bytes: &[u8]) -> (bool, Vec<String>) {
    if bytes == SUBSUMED_REFERENCE_EXT {
        return (true, Vec::new());
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return (false, Vec::new());
    };
    if value.get("kind").and_then(|v| v.as_str()) != Some("growth") {
        return (false, Vec::new());
    }
    let mut terms: Vec<String> = value
        .get("terms")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
        .filter(|term| {
            term.len() == 64
                && term
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
        .map(str::to_string)
        .collect();
    terms.sort();
    terms.dedup();
    (false, terms)
}

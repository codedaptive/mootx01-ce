// feature_extractors/encode_payload.rs
//
// `encode_payload`.

// MARK: - Payload helper

/// Canonical key-sorted, length-prefixed binary encoding.
pub fn encode_payload(kvs: &[(&str, &str)]) -> Vec<u8> {
    let mut sorted: Vec<&(&str, &str)> = kvs.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    let mut out = Vec::new();
    for (k, v) in sorted {
        let k_bytes = k.as_bytes();
        let v_bytes = v.as_bytes();
        out.extend_from_slice(&(k_bytes.len() as u32).to_be_bytes());
        out.extend_from_slice(k_bytes);
        out.extend_from_slice(&(v_bytes.len() as u32).to_be_bytes());
        out.extend_from_slice(v_bytes);
    }
    out
}

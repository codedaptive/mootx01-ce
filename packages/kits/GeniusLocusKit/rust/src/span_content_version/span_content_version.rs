//! The FNV-1a 64 content version stamped on persisted span rows.

/// FNV-1a 64-bit content version, rendered as lower-case fixed-width hex.
pub fn span_content_version(content: &str) -> String {
    let mut hash: u64 = 14_695_981_039_346_656_037;
    for byte in content.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(1_099_511_628_211);
    }
    format!("{hash:016x}")
}

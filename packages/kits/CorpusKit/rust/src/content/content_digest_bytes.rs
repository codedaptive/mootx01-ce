// content_digest_bytes.rs: `content_digest_bytes`, the lowercase SHA-256 hex of raw bytes.

use substrate_kernel::sha256;

/// Digest of raw bytes — the basis-generation anchor (lowercase SHA-256
/// hex of a serialized basis blob).
pub fn content_digest_bytes(bytes: &[u8]) -> String {
    // Written from a table: the same text `format!("{b:02x}")` per byte
    // produced, without a String per byte (a container-centroid rebuild takes
    // millions of digests).
    const TABLE: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for b in sha256::hash(bytes).iter() {
        out.push(TABLE[(b >> 4) as usize] as char);
        out.push(TABLE[(b & 0x0f) as usize] as char);
    }
    out
}

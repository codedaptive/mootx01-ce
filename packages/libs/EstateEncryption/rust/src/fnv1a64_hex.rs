//! FNV-1a-64 of bytes as lowercase hex, the backup record name.

/// FNV-1a-64 of `bytes` as 16 lowercase hex digits. Offset basis
/// 0xcbf29ce484222325, prime 0x100000001b3, the published constants. Used for
/// backup record names only: it is a NAME, not a security check, which is why
/// every record also carries its directory path and is matched on it.
pub fn fnv1a64_hex(bytes: &[u8]) -> String {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(PRIME);
    }
    format!("{hash:016x}")
}

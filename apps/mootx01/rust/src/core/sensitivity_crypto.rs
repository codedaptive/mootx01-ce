//! core/sensitivity_crypto.rs — the constant-time byte comparison that
//! sensitivity password verification (`sensitivity_hashes::verify_password`)
//! uses to compare a freshly derived hash with the stored one.
//!
//! The PBKDF2-HMAC-SHA256 derivation itself is SubstrateKernel's
//! `pbkdf2::derive_key`, pinned by that crate's RFC 7914 vector tests.

/// Constant-time byte-slice comparison — used to compare a freshly
/// derived hash against the stored hash so password verification does
/// not leak timing information about how many leading bytes matched.
/// Returns `false` immediately on a length mismatch (length is not
/// secret; only the CONTENT comparison needs to be constant-time).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_eq_matches_and_mismatches() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
        assert!(!constant_time_eq(b"", b"a"));
        assert!(constant_time_eq(b"", b""));
    }
}

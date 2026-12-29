// codechi:test zut
use super::*;

/// Odd-length hex → None.
#[test]
fn hex_dec_rejects_odd_length() {
    assert!(hex_dec("abc").is_none());
}

/// Non-hex chars → None, including a multi-byte character that a byte
/// pair would split; slicing it in pairs would panic without the ASCII guard.
#[test]
fn hex_dec_rejects_non_hex() {
    assert!(hex_dec("zz").is_none());
    assert!(hex_dec("a\u{20ac}").is_none());
}

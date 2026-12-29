// codechi:test zut
use super::*;

#[test]
fn normalize_uses_nfc() {
    assert_eq!(normalize_password("e\u{301}"), vec![0xc3, 0xa9]);
}

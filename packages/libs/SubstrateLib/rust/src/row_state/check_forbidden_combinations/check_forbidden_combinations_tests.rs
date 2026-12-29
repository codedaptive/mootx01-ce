// codechi:test rit
use super::*;

#[test]
fn i22_secret_cannot_be_exportable() {
    // sensitivity=secret(48) bits 6-11, exportability=public(32) bits 12-17
    let adj = (48i64 << 6) | (32i64 << 12);
    let fields = BitmapFields { adjective: adj as u64, operational: 0, provenance: 0 };
    let r = check_forbidden_combinations(RowState::Active, fields);
    assert!(matches!(r, Err(RowStateError::ViolatesInvariant(_))), "expected I-22 violation");
}
#[test]
fn i22_secret_non_public_ok() {
    let adj = 48i64 << 6; // secret, exportability=private(0)
    let fields = BitmapFields { adjective: adj as u64, operational: 0, provenance: 0 };
    assert!(check_forbidden_combinations(RowState::Active, fields).is_ok());
}

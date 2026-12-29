// codechi:test zut
use super::*;

#[test]
fn vocabulary_freezes_clean() {
    assert!(
        frozen().is_ok(),
        "LocusKit union must freeze without overlap/collision"
    );
}

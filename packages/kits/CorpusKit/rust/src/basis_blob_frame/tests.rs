// codechi:test zit
use super::*;

#[test]
fn same_magic_other_version_is_stale() {
    assert!(is_stale_version(b"RIB1\x01payload", b"RIB1\x02"));
    assert!(!is_stale_version(b"RIB1\x02payload", b"RIB1\x02"));
}

#[test]
fn other_magic_or_short_blob_is_not_stale() {
    assert!(!is_stale_version(b"PPB1\x01", b"RIB1\x02"), "a keying error is not a version skew");
    assert!(!is_stale_version(b"RIB", b"RIB1\x02"), "too short to frame");
    assert!(!is_stale_version(b"", b"RIB1\x02"));
    assert_eq!(format_version(b"RIB1\x07"), Some(7));
    assert_eq!(format_version(b"RIB1"), None);
}

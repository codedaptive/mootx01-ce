// codechi:test rit
//! The framing rule behind the open-path format-version gate:
//! `basis_blob_frame::is_stale_version` reports a persisted blob as stale only
//! when it carries the current provider magic under another format-version
//! byte. The SQLite open/reindex path that uses the rule is tested in the
//! integration program's integration/basis_format_gate_sqlite_tests.rs.

use corpus_kit::basis_blob_frame;
use corpus_kit_providers::BASIS_FORMAT_VERSION;

#[test]
fn frame_staleness_rule() {
    let current = [b"RIB1".as_slice(), &[BASIS_FORMAT_VERSION]].concat();
    let stale = [b"RIB1".as_slice(), &[BASIS_FORMAT_VERSION.wrapping_sub(1)], &[0, 1, 2]].concat();
    assert!(basis_blob_frame::is_stale_version(&stale, &current));
    assert!(!basis_blob_frame::is_stale_version(&current, &current));
    // A keying error (other magic) is corruption for the decoder, not skew.
    assert!(!basis_blob_frame::is_stale_version(b"PPB1\x01", &current));
    // Too short to frame: never stale (the decoder reports the truncation).
    assert!(!basis_blob_frame::is_stale_version(b"RIB", &current));
    assert_eq!(basis_blob_frame::format_version(&current), Some(BASIS_FORMAT_VERSION));
}

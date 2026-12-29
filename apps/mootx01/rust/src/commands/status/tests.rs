// codechi:test zut
//! commands/status/tests.rs — tests of the status report's helpers.

use super::format_bytes::format_bytes;

#[test]
fn format_bytes_matches_swift_integer_division() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(1023), "1023 B");
    assert_eq!(format_bytes(1024), "1 KB");
    assert_eq!(format_bytes(217_088), "212 KB");
    assert_eq!(format_bytes(5 * 1024 * 1024), "5 MB");
}

// codechi:test zut
use super::reencode_fractional_iso8601;

#[test]
fn fractional_reencode_requires_a_valid_fractional_timestamp() {
    assert_eq!(reencode_fractional_iso8601("2026-08-23T09:00:00.125Z").as_deref(), Some("2026-08-23T09:00:00.125Z"));
    assert_eq!(reencode_fractional_iso8601("2026-08-23T09:00:00Z"), None);
    assert_eq!(reencode_fractional_iso8601("not a date"), None);
}

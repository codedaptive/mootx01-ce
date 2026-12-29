// codechi:test zut
use super::reencode_iso8601;

#[test]
fn reencode_accepts_whole_and_fractional_seconds_and_refuses_invalid_text() {
    assert_eq!(reencode_iso8601("2026-08-23T09:00:00Z").as_deref(), Some("2026-08-23T09:00:00.000Z"));
    assert_eq!(reencode_iso8601("2026-08-23T09:00:00.125Z").as_deref(), Some("2026-08-23T09:00:00.125Z"));
    assert_eq!(reencode_iso8601("not a date"), None);
}

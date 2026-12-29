// codechi:test zut
use crate::iso8601_seconds::iso8601_seconds;

#[test]
fn formats_epoch_as_utc_whole_seconds() {
    assert_eq!(iso8601_seconds(0), "1970-01-01T00:00:00Z");
}

#[test]
fn formats_stamp_time_as_utc_whole_seconds() {
    assert_eq!(iso8601_seconds(1_700_000_000), "2023-11-14T22:13:20Z");
}

#[test]
fn formats_leap_day_as_utc_whole_seconds() {
    assert_eq!(iso8601_seconds(951_782_400), "2000-02-29T00:00:00Z");
}

#[test]
fn formats_far_future_as_utc_whole_seconds() {
    // 1970 to 2100: 130 years, including 32 leap days = 47,482 days.
    assert_eq!(iso8601_seconds(4_102_444_800), "2100-01-01T00:00:00Z");
}

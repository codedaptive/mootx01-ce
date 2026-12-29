// codechi:test zut
use super::ms_to_iso8601_utc::ms_to_iso8601_utc;

#[test]
fn ms_to_iso8601_utc_epoch() {
    // Epoch itself: 1970-01-01T00:00:00Z
    assert_eq!(ms_to_iso8601_utc(0), "1970-01-01T00:00:00Z");
}

#[test]
fn ms_to_iso8601_utc_known_timestamp() {
    // 2025-07-04T15:00:00Z = 1_751_641_200 seconds = 1_751_641_200_000 ms
    assert_eq!(ms_to_iso8601_utc(1_751_641_200_000), "2025-07-04T15:00:00Z");
}

#[test]
fn ms_to_iso8601_utc_midnight() {
    // 2025-07-05T00:00:00Z = 1_751_673_600 seconds
    assert_eq!(ms_to_iso8601_utc(1_751_673_600_000), "2025-07-05T00:00:00Z");
}

#[test]
fn ms_to_iso8601_utc_sub_second_truncated() {
    // 500 ms into the epoch: still 1970-01-01T00:00:00Z (truncated to seconds)
    assert_eq!(ms_to_iso8601_utc(500), "1970-01-01T00:00:00Z");
}

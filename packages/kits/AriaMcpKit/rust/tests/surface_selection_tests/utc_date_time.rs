// codechi:test zut
//! The RFC 3339 UTC check the schema walk uses.

use super::support::is_utc_date_time;

/// `is_utc_date_time` must reject a calendar day that does not exist, not only a
/// month or day outside its range. The valid vectors are leap days in 2000 (divisible
/// by 400) and 2020 (divisible by 4, not by 100), plus the last day of a 30-day month
/// and of a non-leap February. The invalid vectors are February 29 in 1900 (divisible
/// by 100, not by 400) and in 2021, April 31, month 00 and day 00.
#[test]
fn is_utc_date_time_requires_calendar_validity() {
    let valid = [
        "2000-02-29T00:00:00Z",
        "2020-02-29T00:00:00Z",
        "2021-02-28T00:00:00Z",
        "2021-04-30T00:00:00Z",
    ];
    let invalid = [
        "1900-02-29T00:00:00Z",
        "2021-02-29T00:00:00Z",
        "2021-04-31T00:00:00Z",
        "2021-00-15T00:00:00Z",
        "2021-01-00T00:00:00Z",
    ];
    let mut rejected_valid = Vec::new();
    for text in valid {
        if !is_utc_date_time(text) {
            rejected_valid.push(text);
        }
    }
    let mut accepted_invalid = Vec::new();
    for text in invalid {
        if is_utc_date_time(text) {
            accepted_invalid.push(text);
        }
    }
    assert!(rejected_valid.is_empty(), "calendar-valid instants must be accepted: {rejected_valid:?}");
    assert!(accepted_invalid.is_empty(), "calendar-invalid instants must be rejected: {accepted_invalid:?}");
}

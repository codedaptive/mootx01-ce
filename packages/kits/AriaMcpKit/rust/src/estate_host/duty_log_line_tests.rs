// codechi:test rit
// Pins the duty log line's text for each count it is given.
use genius_locus_kit::brain::duty_queue::DutyKind::{SpanEncode, SubjectBackfill};

use super::duty_log_line::duty_log_line;

#[test]
fn duty_log_line_format() {
    let rows = [
        (SubjectBackfill, 3, 2, 1, 40, "AriaResident duty subject-backfill: 3 paid, 2 refused, 1 skipped, 40 remaining"),
        (SubjectBackfill, 0, 0, 12, 12, "AriaResident duty subject-backfill: 0 paid, 0 refused, 12 skipped, 12 remaining"),
        (SpanEncode, 5, 0, 0, 0, "AriaResident duty span-encode: 5 paid, 0 refused, 0 skipped, 0 remaining"),
    ];

    for (kind, paid, refused, skipped, remaining, expected) in rows {
        assert_eq!(
            duty_log_line(kind, paid, refused, skipped, remaining),
            expected,
            "row: {kind:?}, {paid}, {refused}, {skipped}, {remaining}"
        );
    }
}

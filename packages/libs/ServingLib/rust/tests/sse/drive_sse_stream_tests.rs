// codechi:test zit
use serving_lib::drive_sse_stream;

use super::support::{written, CountingTimer, RecordingSink};

#[test]
fn drive_sse_stream_writes_head_then_one_heartbeat_per_tick() {
    let cases: [(&str, bool, usize, usize, Vec<String>, usize); 5] = [
        ("head write fails", false, 9, 9, written(true, 0), 0),
        ("timer stops at once", true, 9, 0, written(true, 0), 1),
        ("three ticks then stop", true, 9, 3, written(true, 3), 4),
        ("second heartbeat write fails", true, 1, 5, written(true, 2), 2),
        ("first heartbeat write fails", true, 0, 5, written(true, 1), 1),
    ];
    for (row, head_ok, comments_ok, ticks, expected_written, expected_waits) in cases {
        let mut sink = RecordingSink::new(head_ok, comments_ok);
        let mut timer = CountingTimer::new(ticks, None);
        drive_sse_stream(&mut sink, &mut timer);
        assert_eq!(sink.written, expected_written, "row: {row}");
        assert_eq!(timer.waits, expected_waits, "row: {row}");
    }
}

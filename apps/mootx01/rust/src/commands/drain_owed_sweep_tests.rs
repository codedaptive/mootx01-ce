// codechi:test rit
use std::cell::RefCell;
use std::time::Duration;

use aria_mcp::interface_tools::ReindexSweepError;
use genius_locus_kit::GeniusLocusKitError;

type Row<'a> = (
    &'a str,
    Result<usize, GeniusLocusKitError>,
    Result<usize, ReindexSweepError>,
    &'a [(i64, Option<Duration>)],
    &'a [&'a str],
    bool,
);

#[test]
fn drain_owed_sweep_queues_owed_drawers_under_the_cap() {
    let mut closed_uuid = [0u8; 16];
    closed_uuid[15] = 0x2A;
    let rows: [Row; 6] = [
        ("owed 0", Ok(0), Ok(0), &[], &[], false),
        (
            "owed 3, queued 3",
            Ok(3),
            Ok(3),
            &[(42, Some(Duration::from_secs(3600)))],
            &[
                "mootx01 drain: 3 drawer(s) have no index and no encode job \u{2014} queueing them",
                "mootx01 drain: queued 3 drawer(s) for encode",
            ],
            false,
        ),
        (
            "owed 2, queue fails",
            Ok(2),
            Err(ReindexSweepError::Failed("drain timeout".to_string())),
            &[(42, Some(Duration::from_secs(3600)))],
            &[
                "mootx01 drain: 2 drawer(s) have no index and no encode job \u{2014} queueing them",
                "mootx01 drain warning: queueing unindexed drawers failed: drain timeout \u{2014} continuing",
            ],
            false,
        ),
        (
            "owed 2, queue closed",
            Ok(2),
            Err(ReindexSweepError::EstateNotOpen { estate_uuid: closed_uuid }),
            &[(42, Some(Duration::from_secs(3600)))],
            &[
                "mootx01 drain: 2 drawer(s) have no index and no encode job \u{2014} queueing them",
                "mootx01 drain: \u{2717} queueing unindexed drawers failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit \u{2014} run `mootx01 drain` to retry",
            ],
            true,
        ),
        (
            "owed closed",
            Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: closed_uuid }),
            Ok(0),
            &[],
            &["mootx01 drain: \u{2717} queueing unindexed drawers failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit \u{2014} run `mootx01 drain` to retry"],
            true,
        ),
        (
            "owed fails",
            Err(GeniusLocusKitError::CounterExhausted),
            Ok(0),
            &[],
            &["mootx01 drain warning: queueing unindexed drawers failed: HLC counter exhausted: the clock cannot mint a later stamp \u{2014} continuing"],
            false,
        ),
    ];
    for (row, owed, answer, expected_calls, expected_lines, expected_closed) in rows {
        let events: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let calls: RefCell<Vec<(i64, Option<Duration>)>> = RefCell::new(Vec::new());
        let closed = super::drain_owed_sweep(
            owed,
            &(),
            &(),
            42,
            |_: &(), _: &(), now, budget| {
                calls.borrow_mut().push((now, budget));
                events.borrow_mut().push("queue".to_string());
                answer
            },
            &mut |line| events.borrow_mut().push(line),
        );
        assert_eq!(closed, expected_closed, "row: {row}: estate closed");
        assert_eq!(calls.borrow().as_slice(), expected_calls, "row: {row}: queue calls (now, budget)");
        let lines: Vec<String> = events.borrow().iter().filter(|e| *e != "queue").cloned().collect();
        assert_eq!(lines, expected_lines, "row: {row}: lines");
        if !expected_calls.is_empty() {
            assert_eq!(
                events.borrow().iter().position(|e| e == "queue"),
                Some(1),
                "row: {row}: the announcement is logged before queue runs"
            );
        }
    }
}

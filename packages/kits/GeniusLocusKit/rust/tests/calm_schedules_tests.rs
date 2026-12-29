use genius_locus_kit::brain::calm_schedule::{backoff_wait_millis, idle_start_allows};

#[test]
fn rule2_backoff_doubles_to_an_hour() {
    let rows: [(u32, i64); 9] = [
        (1, 60_000), (2, 120_000), (3, 240_000), (4, 480_000), (5, 960_000),
        (6, 1_920_000), (7, 3_600_000), (8, 3_600_000), (u32::MAX, 3_600_000),
    ];
    for (passes, expected) in rows {
        assert_eq!(backoff_wait_millis(passes), expected, "{passes} passes");
    }
}

#[test]
fn rule3_idle_start_allows() {
    let now = 1_000_000_000;
    let rows: [(&str, Option<i64>, Option<i64>, bool); 7] = [
        ("no foreground call has left", None, None, true),
        ("left 29 s ago", Some(now - 29_000), None, false),
        ("left 30 s ago", Some(now - 30_000), None, true),
        ("left 5 s ago, queued 599 s ago", Some(now - 5_000), Some(now - 599_000), false),
        ("left 5 s ago, queued 600 s ago", Some(now - 5_000), Some(now - 600_000), true),
        ("left in the caller's future", Some(now + 1_000), None, false),
        ("left at i64::MIN does not overflow", Some(i64::MIN), None, true),
    ];
    for (row, left, queued, expected) in rows {
        assert_eq!(idle_start_allows(left, queued, now), expected, "{row}");
    }
}

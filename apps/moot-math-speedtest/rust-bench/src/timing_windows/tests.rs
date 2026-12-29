// codechi:test zut
use std::time::Duration;

use super::*;

/// The windows are 50/200 ms full and 10/40 ms quick.
#[test]
fn timing_windows_match_the_table() {
    let cases: [(&str, Duration, u64); 4] = [
        ("WARMUP_FULL", WARMUP_FULL, 50),
        ("MEASURE_FULL", MEASURE_FULL, 200),
        ("WARMUP_QUICK", WARMUP_QUICK, 10),
        ("MEASURE_QUICK", MEASURE_QUICK, 40),
    ];
    for (name, window, millis) in cases {
        assert_eq!(window, Duration::from_millis(millis), "{name}");
    }
}

// codechi:test zut
use std::time::{SystemTime, UNIX_EPOCH};

/// Epoch milliseconds read straight from the system clock, independent of `now_ms`.
fn clock_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after epoch").as_millis()
}

#[test]
fn now_ms_reads_the_clock_in_epoch_milliseconds() {
    let before = clock_ms();
    let read = super::now_ms();
    let after = clock_ms();
    // A seconds value (about 1/1000 of `before`) or a fixed value falls outside the bracket.
    let read = u128::try_from(read).expect("now_ms is not negative");
    assert!(before <= read && read <= after, "now_ms {read} outside [{before}, {after}]");
}

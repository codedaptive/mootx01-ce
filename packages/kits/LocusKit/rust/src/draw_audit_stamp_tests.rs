// codechi:test rit
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use substrate_types::hlc::{HLCGenerator, HLC};

use crate::error::LocusKitError;

const NOW: i64 = 4_000_000_000_000;

#[test]
fn draws_at_same_millisecond_are_distinct_and_ordered() {
    let hlc = Mutex::new(HLCGenerator::new(73));
    let a = super::draw_audit_stamp(&hlc, NOW).unwrap();
    let b = super::draw_audit_stamp(&hlc, NOW).unwrap();

    assert_eq!(a, HLC::new(NOW, 0, 73));
    assert_eq!(b, HLC::new(NOW, 1, 73));
    assert!(a < b);
}

#[test]
fn earlier_now_still_draws_after_last_stamp() {
    let hlc = Mutex::new(HLCGenerator::new(73));
    let first = super::draw_audit_stamp(&hlc, NOW).unwrap();
    let second = super::draw_audit_stamp(&hlc, NOW - 10_000).unwrap();

    assert_eq!(second, HLC::new(NOW, 1, 73));
    assert!(first < second);
}

#[test]
fn poisoned_lock_returns_database_unavailable() {
    let hlc = Mutex::new(HLCGenerator::new(73));
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = hlc.lock().unwrap();
        panic!("poison the lock");
    }));

    assert!(matches!(
        super::draw_audit_stamp(&hlc, NOW),
        Err(LocusKitError::DatabaseUnavailable(_))
    ));
}

#[test]
fn exhausted_generator_refuses_with_hlc_counter_exhausted() {
    let hlc = Mutex::new(HLCGenerator::with_state(73, i64::MAX, i32::MAX));

    assert_eq!(super::draw_audit_stamp(&hlc, NOW), Err(LocusKitError::HlcCounterExhausted));
}

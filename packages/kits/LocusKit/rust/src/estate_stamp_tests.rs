// codechi:test rit
use persistence_kit::StorageError;
use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;

use super::estate_stamp;
use crate::clock_refusal::CLOCK_EXHAUSTED_REFUSAL;
use crate::estate_clock::install;

#[test]
fn estate_stamp_draws_from_the_estate_clock_or_refuses_when_exhausted() {
    // (case, installed generator, expected result, clock state afterwards)
    let refused = Err(StorageError::ConstraintViolation { detail: CLOCK_EXHAUSTED_REFUSAL.to_string() });
    let rows = [
        ("exhausted", HLCGenerator::with_state(1, i64::MAX, i32::MAX), refused,
            HLC { physical_time: i64::MAX, logical_count: i32::MAX, node_id: 1 }),
        ("live", HLCGenerator::with_state(7, 5_000, 2), Ok(HLC { physical_time: 5_000, logical_count: 3, node_id: 7 }),
            HLC { physical_time: 5_000, logical_count: 3, node_id: 7 }),
    ];
    for (case, generator, expected, after) in rows {
        let text = Uuid::new_v4().to_string();
        let clock = install(&text, generator);
        assert_eq!(estate_stamp(&text, 1_000), expected, "{case}");
        assert_eq!(clock.lock().unwrap().current_time(), after, "{case}: clock state");
    }
}

#[test]
fn poisoned_clock_lock_returns_backend_unavailable() {
    let text = Uuid::new_v4().to_string();
    let clock = crate::estate_clock::shared(&text);
    let _ = std::thread::spawn(move || {
        let _guard = clock.lock().unwrap();
        panic!("poison the estate clock");
    })
    .join();

    assert!(matches!(estate_stamp(&text, 1_000), Err(StorageError::BackendUnavailable { .. })));
}

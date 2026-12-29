// codechi:test zit
//! The subject backfill sweep refuses a handle removed from the estate registry.
//! It reads `registry` (private to the coordinator) and `subject_producers`
//! (`pub(crate)`), neither visible outside the crate, so it is a lib test.

use super::{support::open_one, *};

#[test]
fn open_check_registry_subject_backfill_sweep() {
    let (mut kit, handle) = open_one();
    assert!(!kit.subject_producers.contains_key(&handle));
    kit.registry.remove(&handle);
    let result = kit.subject_backfill_sweep(&handle, 1, 0);
    assert!(matches!(result, Err(GeniusLocusKitError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid));
}

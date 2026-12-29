use std::sync::{Mutex, PoisonError};

use super::fact_cycle::FactCycle;

/// Clones the slot's cycle out, releasing the lock before the caller runs it:
/// the cycle locks the coordinator, and the reconciler writes the slot.
pub(crate) fn current_fact_cycle(slot: &Mutex<Option<FactCycle>>) -> Option<FactCycle> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

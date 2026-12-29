use std::sync::{Mutex, PoisonError};

use super::fact_cycle::FactCycle;

/// Stores `built` as the slot's cycle (`Some` replaces, `None` empties) and
/// returns it.
pub(crate) fn record_fact_cycle(slot: &Mutex<Option<FactCycle>>, built: Option<FactCycle>) -> Option<FactCycle> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).clone_from(&built);
    built
}

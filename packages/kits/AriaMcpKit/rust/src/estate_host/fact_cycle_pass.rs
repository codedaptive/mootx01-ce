//! One run of the fact duty worker: pay through the cycle the slot holds now.
//! Kept apart from the worker's loop so the per-run choice (which cycle runs,
//! and that an empty slot runs nothing) can be tested without a thread.

use std::sync::Mutex;

use super::current_fact_cycle::current_fact_cycle;
use super::fact_cycle::FactCycle;
use crate::runtime::FactExtractionCycleError;

/// Runs the slot's current cycle once and returns its result; `None` when the
/// slot is empty. The slot lock is released before the cycle runs, because the
/// cycle locks the coordinator and the reconciler writes the slot.
pub(crate) fn fact_cycle_pass(slot: &Mutex<Option<FactCycle>>) -> Option<Result<i64, FactExtractionCycleError>> {
    current_fact_cycle(slot).map(|cycle| cycle())
}

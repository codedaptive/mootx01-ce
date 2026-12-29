//! The one hybrid logical clock generator per estate (SPEC I-28: one
//! generator per HLC-ordered sequence). The drawer store, the inbound seam and
//! the upgrade backfills all stamp an estate's audit log, and the seam its
//! `erasure_ledger`, so they draw from one shared generator; separate
//! generators would not see each other's state and could emit equal or
//! out-of-order stamps.
//!
//! The registry is process-wide and holds its clocks strongly, keyed by the
//! manifest's raw `estate_uuid` text: a store opened later, the seam and the
//! backfills find the same clock whatever opened first. The registry lock is
//! held only to find or make an entry, never while stamping; each clock's
//! mutex is a leaf lock. A poisoned registry lock is recovered, as is a clock's
//! lock in [`install`]: the map holds only finished entries, and [`install`]
//! writes a clock's whole state at once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use substrate_types::hlc::HLCGenerator;

/// An estate's shared generator.
pub(crate) type EstateClock = Arc<Mutex<HLCGenerator>>;

static REGISTRY: OnceLock<Mutex<HashMap<String, EstateClock>>> = OnceLock::new();

/// The estate clock's node id for the raw `estate_uuid` text: FNV-1a 32 of the
/// text, masked to a non-negative `i32`. The Swift port hashes the same bytes.
pub(crate) fn node_id(estate_text: &str) -> i32 {
    (substrate_types::fnv::hash32(estate_text) & 0x7FFF_FFFF) as i32
}

/// The estate's clock, made on first use at [`node_id`] with zero state.
pub(crate) fn shared(estate_text: &str) -> EstateClock {
    let registry = REGISTRY.get_or_init(|| Mutex::new(HashMap::new()));
    registry
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(estate_text.to_string())
        .or_insert_with(|| Arc::new(Mutex::new(HLCGenerator::new(node_id(estate_text)))))
        .clone()
}

/// The estate's clock, taking `generator`'s node and advanced to at least its
/// state: the later (physical, logical) of the clock's and `generator`'s. An
/// install never moves the clock backward (I-28), so no later stamp can tie
/// with or sort before one already drawn. The clock itself is kept, so every
/// holder of it, a store opened earlier included, stamps from the result.
pub(crate) fn install(estate_text: &str, generator: HLCGenerator) -> EstateClock {
    let clock = shared(estate_text);
    let mut current = clock.lock().unwrap_or_else(PoisonError::into_inner);
    let (held, injected) = (current.current_time(), generator.current_time());
    *current = if (injected.physical_time, injected.logical_count) >= (held.physical_time, held.logical_count) {
        generator
    } else {
        HLCGenerator::with_state(generator.node_id, held.physical_time, held.logical_count)
    };
    drop(current);
    clock
}

#[cfg(test)]
#[path = "estate_clock_tests.rs"]
mod tests;

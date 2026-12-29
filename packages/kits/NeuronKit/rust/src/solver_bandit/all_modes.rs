// solver_bandit/all_modes.rs
//
// The `ALL_MODES` constant.

use super::DreamingTriggerMode;

/// All dreaming trigger mode variants in declaration order (Timer, Event, Hybrid).
///
/// Arm indices are stable: `select` draws from the RNG in this order, so
/// reordering would change seeded selections.
pub(super) const ALL_MODES: [DreamingTriggerMode; 3] = [
    DreamingTriggerMode::Timer,
    DreamingTriggerMode::Event,
    DreamingTriggerMode::Hybrid,
];

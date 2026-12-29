// dreaming_cycle/reward_source.rs
//
// The `RewardSource` trait.

use super::{RecallTraceItem, RewardSourceKind};

/// Reward seam: derive a reward in `[0, 1]` from a recall-trace row.
///
/// Derivation per NEURONKIT_SPEC § 9 C-15.
/// Implementations must report their `kind()` so callers and conformance
/// tests can assert which source is wired.
pub trait RewardSource {
    /// The signal this source derives reward from.
    fn kind(&self) -> RewardSourceKind;

    /// Derived reward for a recall-trace row, in `[0, 1]`.
    fn reward(&self, item: &RecallTraceItem) -> f32;
}

// solver_bandit/deserialize_for_solver_bandit.rs
//
// `Deserialize` for `SolverBandit`.

use serde::Deserialize;

use super::{Arm, SolverBandit};

/// Custom `Deserialize` that validates arm count after decoding.
///
/// A persisted JSON with the wrong number of arms (truncated write,
/// schema mismatch across versions) falls back to a fresh uniform-prior
/// bandit rather than leaving a corrupt `select()` state.
impl<'de> serde::Deserialize<'de> for SolverBandit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Raw {
            arms: Vec<Arm>,
        }
        let raw = Raw::deserialize(d)?;
        Ok(SolverBandit { arms: raw.arms }.validate())
    }
}

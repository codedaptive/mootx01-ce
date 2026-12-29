// lattice_scoring/lattice_verb_error.rs — the typed error of the active-scorer review and
// apply verbs (SPEC B-2).

use crate::handle::EstateUuid;

/// Why `review_active_lattice_scores` or `apply_active_lattice_scores` failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LatticeVerbError {
    /// The handle's estate is not open. Swift twin: `GeniusLocusKitError.estateNotOpen`.
    EstateNotOpen { estate_uuid: EstateUuid },
    /// A blank actor id on apply while a scorer is active. Swift twin:
    /// `LatticeScoreError.invalidPolicy`.
    InvalidPolicy,
    /// A storage or derivation error, carried as its message. Swift rethrows the underlying error.
    Underlying { reason: String },
}

// lattice_scoring/lattice_verb_error_display.rs — the text of `LatticeVerbError`.

use super::LatticeVerbError;
use crate::coordinator::GeniusLocusKitError;

/// `EstateNotOpen` renders through `GeniusLocusKitError`'s Display, so the text lives once;
/// `Underlying` is its reason, which already carries the inner error's own text.
impl std::fmt::Display for LatticeVerbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EstateNotOpen { estate_uuid } => {
                std::fmt::Display::fmt(&GeniusLocusKitError::EstateNotOpen { estate_uuid: *estate_uuid }, f)
            }
            Self::InvalidPolicy => f.write_str("invalid lattice policy"),
            Self::Underlying { reason } => f.write_str(reason),
        }
    }
}

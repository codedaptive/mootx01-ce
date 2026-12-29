use model_runtime_kit::{RungFailure, RuntimeFailure};

use crate::lattice_rung_error::LatticeRungError;

pub(crate) fn absent(text: &str) -> RungFailure<LatticeRungError> {
    RungFailure::Absent(LatticeRungError { failure: RuntimeFailure::UnavailableBackend, text: text.into() })
}

pub(crate) fn error(failure: RuntimeFailure, text: &str) -> LatticeRungError {
    LatticeRungError { failure, text: text.into() }
}

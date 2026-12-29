use model_runtime_kit::{RungFailure, RuntimeFailure};

use crate::lattice_rung_error::LatticeRungError;

pub(crate) fn lattice_rung_failure(failure: RungFailure<String>) -> RungFailure<LatticeRungError> {
    match failure {
        RungFailure::Absent(text) => RungFailure::Absent(LatticeRungError { failure: RuntimeFailure::UnavailableBackend, text }),
        RungFailure::Refused(text) => RungFailure::Refused(LatticeRungError { failure: RuntimeFailure::ResourceDenied, text }),
        RungFailure::Failed(text) => RungFailure::Failed(LatticeRungError { failure: RuntimeFailure::UnavailableBackend, text }),
        RungFailure::Asset(text) => RungFailure::Failed(LatticeRungError { failure: RuntimeFailure::AssetMismatch, text }),
    }
}

#[cfg(test)]
#[path = "lattice_rung_failure_tests.rs"]
mod tests;

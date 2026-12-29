use model_runtime_kit::RuntimeFailure;

use crate::diagnostics_enabled::diagnostics_enabled;

/// Preserve the typed public failure while exposing native diagnostics only when requested.
pub(crate) fn inference_failure(error: impl std::fmt::Display) -> RuntimeFailure {
    if diagnostics_enabled() {
        eprintln!("lattice classifier inference: {error}");
    }
    RuntimeFailure::InferenceFailed
}

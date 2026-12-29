//! The runtime's inference failure, with native diagnostics on request.
use model_runtime_kit::RuntimeFailure;

/// Preserve the typed public failure while exposing native diagnostics only when requested.
pub(crate) fn inference_failure(error:impl std::fmt::Display)->RuntimeFailure {
 if std::env::var_os("MOOT_NATIVE_FACT_DIAGNOSTICS").is_some(){eprintln!("GLiClass native inference: {error}");}
 RuntimeFailure::InferenceFailed
}

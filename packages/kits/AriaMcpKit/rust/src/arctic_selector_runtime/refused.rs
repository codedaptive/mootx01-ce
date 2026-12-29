//! `refused`: reports a refused fact package and returns `UnsupportedPackage`.
use model_runtime_kit::RuntimeFailure;

/// Reports why a fact package is refused and returns `UnsupportedPackage`,
/// which leaves fact extraction off. `RuntimeFailure` carries no reason, so
/// serve would otherwise say only "unsupported package" (for example for a
/// selector package whose templates are not schema_version 2).
pub(in crate::process_model_runtime) fn refused(what: &str, reason: &str) -> RuntimeFailure {
    eprintln!("AriaResident: {what} refused: {reason}");
    RuntimeFailure::UnsupportedPackage
}

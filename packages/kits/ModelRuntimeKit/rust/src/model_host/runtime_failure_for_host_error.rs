use crate::protocol::runtime_failure_named;
use crate::RuntimeFailure;
use super::ModelHostError;

/// The `RuntimeFailure` a load's `ModelHostError` reaches the caller as: a
/// failure named by `Failed` is that failure (MODELRUNTIMEKIT_SPEC § The compute
/// ladder); an engine refusal is `ResourceDenied` (§ The compute ladder); a
/// package no single loader serves (`NotHosted`: none matches, or two or more
/// do) is `UnsupportedPackage` (§ The mootai child); anything else,
/// `Unavailable`, `Unloaded` and a name no failure has included, carries no
/// typed reason and is `UnavailableBackend`.
pub(crate) fn runtime_failure_for_host_error(error: &ModelHostError) -> RuntimeFailure {
    match error {
        ModelHostError::Failed(name) => runtime_failure_named(name).unwrap_or(RuntimeFailure::UnavailableBackend),
        ModelHostError::EngineRefused { .. } => RuntimeFailure::ResourceDenied,
        // No single loader serves the package (none matches, or two or more do): the child refuses it.
        ModelHostError::NotHosted(_) => RuntimeFailure::UnsupportedPackage,
        _ => RuntimeFailure::UnavailableBackend,
    }
}

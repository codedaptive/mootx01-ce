use model_runtime_kit::{load_registered_backend,ModelPackageDescriptor,ModelRuntimeBackend,RuntimeFailure};
use super::backend_registrations;

/// `descriptor` loaded in this process through ModelRuntimeKit's one-match
/// load (`load_registered_backend`) over `backend_registrations()`, the same
/// registrations mootai's host uses, so no model is served by two loaders; no
/// catch-all and no judge digest. That load checks the descriptor's identity
/// first (`validate_identity`): one that fails is `Some(Err(UnsupportedPackage))`, before
/// any registration is matched. `None` when no registration matches a
/// descriptor whose identity passes. Two or more matching is
/// `UnsupportedPackage` and none loads (ModelRuntimeKit's
/// `select_backend_loader`). A loader's `ModelHostError` reaches the caller
/// through ModelRuntimeKit's `runtime_failure_for_host_error`, which maps
/// `NotHosted` to `UnsupportedPackage`.
pub(super) fn registered_backend(descriptor:&ModelPackageDescriptor)
    ->Option<Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure>> {
    load_registered_backend(&backend_registrations(),None,descriptor,None)
}

// Every test here loads a real registration, so each needs one of these features.
#[cfg(all(test,any(feature="native-recall-compression",feature="native-classifier")))]
#[path="registered_backend_tests.rs"]
mod tests;

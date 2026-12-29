use crate::{ModelPackageDescriptor, RuntimeFailure};
use super::{BackendLoader, BackendRegistration};

/// The loader of `descriptor`'s package under the one-match rule
/// (MODELRUNTIMEKIT_SPEC § The model worker program): the one registration that matches it, else
/// `catch_all`. `None` when nothing matches and there is no catch-all;
/// `UnsupportedPackage` when two or more match, so no model is served by two
/// loaders.
pub(super) fn select_backend_loader<'a>(registrations: &'a [BackendRegistration], catch_all: Option<&'a BackendLoader>,
    descriptor: &ModelPackageDescriptor) -> Option<Result<&'a BackendLoader, RuntimeFailure>> {
    let mut matching = registrations.iter().filter(|registration| (registration.matches)(descriptor));
    match (matching.next(), matching.next()) {
        (Some(registration), None) => Some(Ok(&registration.load)),
        (None, _) => catch_all.map(Ok),
        (Some(_), Some(_)) => Some(Err(RuntimeFailure::UnsupportedPackage)),
    }
}

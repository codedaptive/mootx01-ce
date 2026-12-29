use model_runtime_kit::{ModelPackageDescriptor,RuntimeFailure};
use fact_extraction_kit_providers::fact_judge_runtime::BACKEND_ABI;
use super::{backend_registrations,JUDGE_BACKENDS};

/// Why `descriptor` does not load when this process has no mootai child, or
/// `None` when it loads in this process. A package a kit's registration
/// matches loads only in the child (MODELRUNTIMEKIT_SPEC § The mootai child,
/// what it hosts), so with no child it is `UnavailableBackend`. A judge the
/// activation did not validate is `UnsupportedPackage` first, as in Swift's
/// `ProductNativeFactory.load`.
pub(super) fn registered_without_child(descriptor:&ModelPackageDescriptor)->Option<RuntimeFailure> {
    if !kit_registration_matches(descriptor) { return None; }
    if descriptor.backend_abi==BACKEND_ABI && JUDGE_BACKENDS.judge_template_sha256(descriptor).is_none() {
        return Some(RuntimeFailure::UnsupportedPackage);
    }
    Some(RuntimeFailure::UnavailableBackend)
}

/// Whether a registration of the product's kits matches `descriptor`, by the
/// registration's own matcher: one of `backend_registrations()`, or, with
/// arctic-selector, FactExtractionKit's `fact_extraction_host_registration`
/// (judges, the Arctic member and selector, GLiClass finder members). Only its
/// matcher is read, so the selector's library digest is never asked for.
fn kit_registration_matches(descriptor:&ModelPackageDescriptor)->bool {
    if backend_registrations().iter().any(|registration|(registration.matches)(descriptor)) { return true; }
    #[cfg(feature="arctic-selector")]
    {
        let fact_extraction=fact_extraction_kit_providers::fact_extraction_host_registration
            ::fact_extraction_host_registration(|_|None);
        if (fact_extraction.matches)(descriptor) { return true; }
    }
    false
}

#[cfg(test)]
#[path="registered_without_child_tests.rs"]
mod tests;

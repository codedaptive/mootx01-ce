//! The runtime-package loaders of the serve host and the bench classifier host.

use fact_extraction_kit_providers::fact_extraction_host_registration::fact_extraction_host_registration;
use fact_extraction_kit_providers::{OnnxTinyPackage, EXTRACTOR_MODEL};
use model_runtime_kit::{mootai_wire, process_policy, BackendRegistration, ModelHostLoaders, ModelPackageDescriptor};

pub(crate) fn register_product_backends(loaders: &mut ModelHostLoaders) {
    loaders.backends = Some(mootai_wire::backend_loader(|descriptor, _| {
        aria_mcp::process_model_runtime::product_backend(descriptor)
    }));
    for registration in aria_mcp::process_model_runtime::backend_registrations() {
        loaders.register_backend(registration);
    }
    loaders.register_backend(fact_extraction_host_registration(selector_library_digest));
    loaders.register_backend(BackendRegistration {
        name: OnnxTinyPackage::ARCHITECTURE.into(),
        matches: Box::new(|descriptor| descriptor.architecture == OnnxTinyPackage::ARCHITECTURE),
        load: mootai_wire::walk_backend_loader(EXTRACTOR_MODEL, process_policy::engine_refusal_rule(),
            OnnxTinyPackage::tiny_backend),
    });
}

/// The template-library digest a selected-Tiny selector package is read
/// against: the one its adapter version carries
/// (`arctic-selected-tiny-v2:<digest>`); none when the version has no digest.
fn selector_library_digest(descriptor: &ModelPackageDescriptor) -> Option<String> {
    aria_mcp::process_model_runtime::arctic_selector_runtime::selected_library_digest(&descriptor.adapter_version)
        .ok()
        .map(String::from)
}

#[cfg(test)]
#[path = "register_product_backends_tests.rs"]
mod tests;

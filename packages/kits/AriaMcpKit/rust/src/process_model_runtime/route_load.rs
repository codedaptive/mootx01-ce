use model_runtime_kit::{ModelPackageDescriptor,ModelRuntimeBackend,ModelRuntimeBackendFactory,RuntimeFailure};
use model_runtime_kit::mootai_child::MootAIChild;
use fact_extraction_kit_providers::{NuExtractRuntimeBackendFactory,OnnxTinyPackage};
use super::{child_hosts,registered_without_child,tiny_unit,InProcessFactory,JUDGE_BACKENDS};

pub(super) fn route_load(descriptor:&ModelPackageDescriptor,child:Option<&MootAIChild>)
    ->Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure> {
    let tiny=descriptor.architecture==OnnxTinyPackage::ARCHITECTURE && descriptor.backend_abi==OnnxTinyPackage::BACKEND_ABI;
    match child {
        None if tiny => Err(RuntimeFailure::UnavailableBackend),
        None => match registered_without_child::registered_without_child(descriptor) {
            Some(failure) => Err(failure),
            None => InProcessFactory.load(descriptor),
        },
        Some(child) if tiny => tiny_through_child(child,descriptor),
        Some(child) if descriptor.backend_abi==fact_extraction_kit_providers::fact_judge_runtime::BACKEND_ABI => {
            match JUDGE_BACKENDS.judge_template_sha256(descriptor) {
                Some(digest) => child.load_backend(descriptor,Some(&digest)),
                None => Err(RuntimeFailure::UnsupportedPackage),
            }
        }
        Some(child) if child_hosts(descriptor) => child.load_backend(descriptor,None),
        Some(_) => Err(RuntimeFailure::UnsupportedPackage),
    }
}

fn tiny_through_child(child:&MootAIChild,descriptor:&ModelPackageDescriptor)
    ->Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure> {
    let mut config=OnnxTinyPackage::worker_config(descriptor)?;
    config.maximum_new_tokens=descriptor.output_limit;
    config.preferred_unit=tiny_unit();
    NuExtractRuntimeBackendFactory {config}.load_in(child,descriptor)
}

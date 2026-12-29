use model_runtime_kit::ModelPackageDescriptor;

pub fn child_hosts(descriptor: &ModelPackageDescriptor) -> bool {
    #[cfg(feature="native-classifier")]
    if descriptor.architecture == lattice_lib_providers::ONNX_LATTICE_CLASSIFIER_ARCHITECTURE {
        return true;
    }
    fact_extraction_kit_providers::hosts(descriptor)
}

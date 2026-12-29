use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};

pub type LatticeModelLoad = std::sync::Arc<
    dyn Fn(&ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>
        + Send
        + Sync,
>;

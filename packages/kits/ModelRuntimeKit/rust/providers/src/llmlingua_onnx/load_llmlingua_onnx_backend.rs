use model_runtime_kit::process_policy;
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use super::{EngineCheck, Form, LLMLinguaOnnxBackendFactory};

pub fn load_llmlingua_onnx_backend(descriptor: &ModelPackageDescriptor, engine_check: Option<EngineCheck>)
    -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    descriptor.validate_identity()?;
    Form::parse(&descriptor.precision).ok_or(RuntimeFailure::UnsupportedPackage)?;
    let library = descriptor.assets.iter().find(|asset| asset.name == "ort-library")
        .ok_or(RuntimeFailure::AssetMismatch)?;
    let factory = LLMLinguaOnnxBackendFactory::with_runtime_library(&library.path)
        .with_intra_threads(process_policy::onnx_intra_op_threads());
    let factory = match engine_check {
        Some(check) => factory.with_engine_check(check),
        None => factory,
    };
    let (backend, placement) = factory.load_placed(descriptor)?;
    eprintln!("mootx01: fact model {placement}");
    Ok(backend)
}

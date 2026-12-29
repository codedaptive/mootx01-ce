use model_runtime_kit::process_policy::LLMLINGUA_LOAD_LABEL;
use model_runtime_kit::{mootai_wire, BackendRegistration};
use super::{load_llmlingua_onnx_backend, EngineCheck};

/// This kit's LLMLingua-2 ONNX packages (`llmlingua2-mbert-onnx`,
/// `llmlingua2-xlmr-onnx`) as a model host registration: each loads through
/// `load_llmlingua_onnx_backend` with `engine_check` when one is given. Under
/// the Wait rule a load's `ResourceDenied` is the host's waiting for
/// `llmlingua` (`mootai_wire::backend_loader_with_refusal`).
/// Swift twin: `LLMLinguaHostRegistration.registration`.
pub fn llmlingua_host_registration(engine_check: Option<EngineCheck>) -> BackendRegistration {
    BackendRegistration {
        name: "llmlingua2-onnx".into(),
        matches: Box::new(|descriptor| matches!(descriptor.architecture.as_str(), "llmlingua2-mbert-onnx" | "llmlingua2-xlmr-onnx")),
        load: mootai_wire::backend_loader_with_refusal(LLMLINGUA_LOAD_LABEL, move |descriptor, _| {
            load_llmlingua_onnx_backend(descriptor, engine_check.clone())
        }),
    }
}

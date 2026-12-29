use model_runtime_kit::{mootai_wire, BackendRegistration, ModelRuntimeBackendFactory};

use crate::onnx_lattice_classifier_architecture::ONNX_LATTICE_CLASSIFIER_ARCHITECTURE;
use crate::onnx_lattice_factory::onnx_lattice_factory;

pub fn onnx_lattice_classifier_registration() -> BackendRegistration {
    let factory = onnx_lattice_factory();
    BackendRegistration {
        name: ONNX_LATTICE_CLASSIFIER_ARCHITECTURE.into(),
        matches: Box::new(|descriptor| {
            descriptor.architecture == ONNX_LATTICE_CLASSIFIER_ARCHITECTURE
                && descriptor.supported_task_kinds.contains("classification")
        }),
        load: mootai_wire::backend_loader(move |descriptor, _| factory.load(descriptor)),
    }
}

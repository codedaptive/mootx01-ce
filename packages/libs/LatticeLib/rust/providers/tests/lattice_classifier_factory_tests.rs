// codechi:test rit
use crate::support::descriptor;
use lattice_lib_providers::{
    load_onnx_lattice_classifier, onnx_lattice_factory, LatticeClassifierFactory, LatticeModelLoad,
    ONNX_LATTICE_CLASSIFIER_ARCHITECTURE,
};
use model_runtime_kit::{
    ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend, ModelRuntimeBackendFactory, RuntimeFailure,
};
use std::sync::Arc;

#[test]
fn onnx_factory_answers_only_the_onnx_architecture() {
    assert_eq!(ONNX_LATTICE_CLASSIFIER_ARCHITECTURE, "fdc-lattice-gliclass-onnx");
    let load: LatticeModelLoad = Arc::new(|_: &ModelPackageDescriptor| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        panic!("load must not run for a refused descriptor")
    });
    let factory = LatticeClassifierFactory::onnx(load);
    let missing = "/nonexistent/lattice-classifier/tokenizer.json";
    let rows = [
        ("other architecture", "fdc-lattice-gliclass-fgz-coreai", "classification", RuntimeFailure::UnsupportedPackage),
        ("generation task", "fdc-lattice-gliclass-onnx", "generation", RuntimeFailure::UnsupportedPackage),
        ("missing asset", "fdc-lattice-gliclass-onnx", "classification", RuntimeFailure::AssetMismatch),
    ];
    for (name, architecture, task, expected) in rows {
        assert_eq!(factory.load(&descriptor(architecture, task, missing)).err(), Some(expected.clone()), "{name}");
        assert_eq!(
            onnx_lattice_factory().load(&descriptor(architecture, task, missing)).err(),
            Some(expected),
            "onnx_lattice_factory: {name}"
        );
    }

    let record = ModelPlacements::default();
    let tokenizer_only = descriptor(ONNX_LATTICE_CLASSIFIER_ARCHITECTURE, "classification", missing);
    assert_eq!(
        load_onnx_lattice_classifier(&tokenizer_only, &record).err(),
        Some(RuntimeFailure::AssetMismatch),
        "no .onnx asset"
    );
    assert!(record.all().is_empty(), "no .onnx asset: no rung attempted");
}

use std::sync::Arc;

use model_runtime_kit::ModelPlacements;

use crate::lattice_classifier_factory::LatticeClassifierFactory;
use crate::load_onnx_lattice_classifier::load_onnx_lattice_classifier;

pub fn onnx_lattice_factory() -> LatticeClassifierFactory {
    LatticeClassifierFactory::onnx(Arc::new(|descriptor| load_onnx_lattice_classifier(descriptor, ModelPlacements::shared())))
}

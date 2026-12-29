use model_runtime_kit::{ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend, RuntimeFailure};

use crate::find_asset::find_asset;
use crate::lattice_classifier_backend::LatticeClassifierBackend;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::load_onnx_lattice_scorer::load_onnx_lattice_scorer;
use crate::load_prompt_tokenizer::load_prompt_tokenizer;

pub fn load_onnx_lattice_classifier(
    descriptor: &ModelPackageDescriptor,
    record: &ModelPlacements,
) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    let model = find_asset(descriptor, ".onnx")?;
    let tokenizer = load_prompt_tokenizer(&find_asset(descriptor, "tokenizer.json")?)?;
    let scorer = load_onnx_lattice_scorer(&model, record)?;
    Ok(Box::new(LatticeClassifierBackend::with_scorer(tokenizer, LatticeClassifierShape::FGZ_CLASSIFIER, scorer)))
}

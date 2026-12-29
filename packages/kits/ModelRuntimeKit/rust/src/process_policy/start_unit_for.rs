use std::collections::BTreeSet;
use crate::ModelComputeUnit;
use super::{gpu_first_models, start_unit, starting_unit};

pub fn start_unit_for(model: &str, package_id: Option<&str>, preferring: ModelComputeUnit) -> ModelComputeUnit {
    start_unit_among(&gpu_first_models(), start_unit(), model, package_id, preferring)
}

pub(crate) fn start_unit_among(
    gpu_first: &BTreeSet<String>,
    start_unit: Option<ModelComputeUnit>,
    model: &str,
    package_id: Option<&str>,
    preferring: ModelComputeUnit,
) -> ModelComputeUnit {
    let named = gpu_first.contains(model) || package_id.is_some_and(|id| gpu_first.contains(id));
    let unit = if preferring == ModelComputeUnit::NeuralEngine && named { ModelComputeUnit::Gpu } else { preferring };
    starting_unit(unit, start_unit)
}

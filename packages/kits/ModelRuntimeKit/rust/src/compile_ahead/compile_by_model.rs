use crate::{process_policy, ModelComputeUnit, ModelHostError};
use super::compile_units::compile_units;
use super::ModelUnitCompile;

pub fn compile_by_model(model: &str, units: &[ModelComputeUnit], announce: impl Fn(&str, ModelComputeUnit) + 'static,
                        load: impl Fn(ModelComputeUnit) -> Result<(), ModelHostError>) -> Vec<ModelUnitCompile> {
    compile_units(model, units, process_policy::engine_refused_in_process, announce, load)
}

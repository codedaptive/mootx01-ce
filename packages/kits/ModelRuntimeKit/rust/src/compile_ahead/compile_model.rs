use crate::{ModelComputeUnit, ModelHostError, ModelHostLoaders};
use super::compile_by_model::compile_by_model;
use super::compile_units::failed_units;
use super::ModelUnitCompile;

type UnitLoad<'a> = Box<dyn Fn(ModelComputeUnit) -> Result<(), ModelHostError> + 'a>;

pub fn compile_model(model: &str, loaders: &ModelHostLoaders, units: &[ModelComputeUnit],
                     announce: impl Fn(&str, ModelComputeUnit) + 'static) -> Vec<ModelUnitCompile> {
    let load: Option<UnitLoad> = match (loaders.span_encoders.get(model), loaders.pair_scorers.get(model)) {
        (Some(encoder), None) => Some(Box::new(|unit| encoder(model, unit).map(drop))),
        (None, Some(scorer)) => Some(Box::new(|unit| scorer(model, unit).map(drop))),
        _ => None,
    };
    match load {
        Some(load) => compile_by_model(model, units, announce, load),
        None => failed_units(model, units, "not hosted"),
    }
}

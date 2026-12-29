use std::rc::Rc;
use crate::{rung_reason, ModelComputeUnit, ModelHostError};
use super::scope::{pinned, Announce};
use super::{CompileOutcome, ModelUnitCompile};

pub(super) fn compile_units(model: &str, units: &[ModelComputeUnit], refused_in_process: fn() -> bool,
                            announce: impl Fn(&str, ModelComputeUnit) + 'static,
                            load: impl Fn(ModelComputeUnit) -> Result<(), ModelHostError>) -> Vec<ModelUnitCompile> {
    let announce: Announce = Rc::new(announce);
    let mut refused = false;
    units.iter().map(|&unit| {
        let barred = unit == ModelComputeUnit::Gpu && (refused || refused_in_process());
        let (loaded, recorded) = pinned(unit, barred, Rc::clone(&announce), || load(unit));
        refused |= unit == ModelComputeUnit::NeuralEngine && matches!(loaded, Err(ModelHostError::EngineRefused { .. }));
        let outcome = match loaded {
            Ok(()) => recorded.unwrap_or(CompileOutcome::Compiled),
            Err(_) if recorded == Some(CompileOutcome::NothingToCompile) => CompileOutcome::NothingToCompile,
            Err(_) if barred => CompileOutcome::BarredByEngineRefusal,
            Err(error) => CompileOutcome::Failed(rung_reason(&error)),
        };
        ModelUnitCompile { model: model.into(), unit, outcome }
    }).collect()
}

pub(super) fn failed_units(model: &str, units: &[ModelComputeUnit], reason: &str) -> Vec<ModelUnitCompile> {
    units.iter().map(|&unit| ModelUnitCompile { model: model.into(), unit, outcome: CompileOutcome::Failed(reason.into()) })
        .collect()
}

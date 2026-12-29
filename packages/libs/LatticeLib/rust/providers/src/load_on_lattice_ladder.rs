use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::{
    walk_under_rule, ModelCompiledEntry, ModelComputeUnit, ModelPlacement, ModelPlacements, RungFailure, WalkFailure,
};

use crate::lattice_classifier_load_label::LATTICE_CLASSIFIER_LOAD_LABEL;
use crate::lattice_rung_error::LatticeRungError;

pub(crate) fn load_on_lattice_ladder<T>(
    record: &ModelPlacements,
    rule: EngineRefusalRule,
    refused_in_process: fn() -> bool,
    note_refusal: fn(),
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
    attempt: impl FnMut(ModelComputeUnit) -> Result<T, RungFailure<LatticeRungError>>,
) -> Result<(T, ModelPlacement), WalkFailure<LatticeRungError>> {
    walk_under_rule(
        LATTICE_CLASSIFIER_LOAD_LABEL,
        None,
        ModelComputeUnit::NeuralEngine,
        &[],
        record,
        rule,
        refused_in_process,
        note_refusal,
        entry,
        attempt,
    )
}

#[cfg(test)]
#[path = "load_on_lattice_ladder_tests.rs"]
mod tests;

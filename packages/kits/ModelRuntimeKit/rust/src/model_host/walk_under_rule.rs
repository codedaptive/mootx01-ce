use std::fmt;
use crate::process_policy::{self, EngineRefusalRule};
use super::{walk_on_ladder, ModelCompiledEntry, ModelComputeUnit, ModelPlacement, ModelPlacements, RungFailure, WalkFailure, WalkRule};

#[allow(clippy::too_many_arguments)]
pub fn walk_under_rule<T, E: fmt::Display>(
    model: &str,
    package_id: Option<&str>,
    preferred: ModelComputeUnit,
    absent: &[ModelComputeUnit],
    placements: &ModelPlacements,
    rule: EngineRefusalRule,
    refused_in_process: fn() -> bool,
    note_refusal: fn(),
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
    attempt: impl FnMut(ModelComputeUnit) -> Result<T, RungFailure<E>>,
) -> Result<(T, ModelPlacement), WalkFailure<E>> {
    let walk_rule = WalkRule {
        refusal: rule,
        start: process_policy::start_unit_for(model, package_id, preferred),
        refused_in_process,
        note_refusal,
    };
    walk_on_ladder(model, walk_rule, absent, placements, entry, attempt)
}

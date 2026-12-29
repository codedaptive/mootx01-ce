use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit, ModelPlacements, RungFailure, WalkFailure};

use crate::model_compute_unit_of::model_compute_unit_of;
use crate::placement_unit_of::placement_unit_of;

#[allow(clippy::too_many_arguments)]
pub(super) fn ladder_walk<T>(
    model: &str,
    requested: PlacementUnit,
    rule: EngineRefusalRule,
    refused_in_process: fn() -> bool,
    note_refusal: fn(),
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
    mut attempt: impl FnMut(ModelComputeUnit) -> Result<Result<(T, &'static str), RungFailure<String>>, EncoderError>,
) -> Result<(T, ComputePlacement), EncoderError> {
    let mut stop: Option<EncoderError> = None;
    let walked = model_runtime_kit::walk_under_rule(model, None, model_compute_unit_of(requested), &[],
        ModelPlacements::shared(), rule, refused_in_process, note_refusal, entry, |unit| {
            if let Some(stop) = &stop { return Err(RungFailure::Failed(stop.to_string())); }
            attempt(unit).unwrap_or_else(|error| {
                let failed = RungFailure::Failed(error.to_string());
                stop = Some(error);
                Err(failed)
            })
        });
    if let Some(stop) = stop { return Err(stop); }
    match walked {
        Ok(((value, provider), placement)) => {
            let unit = placement_unit_of(placement.unit);
            Ok((value, match placement.fallback_reason {
                Some(reason) => ComputePlacement::fallback(unit, provider, reason),
                None => ComputePlacement::on(unit, provider),
            }))
        }
        Err(WalkFailure::Refused(reason)) => Err(EncoderError::EngineRefused(reason)),
        Err(WalkFailure::Failed(error)) => Err(EncoderError::LoadFailed(error)),
        Err(WalkFailure::NoRung(reasons)) => Err(EncoderError::ModelUnavailable(format!("{model}: {reasons}"))),
    }
}

#[cfg(test)]
#[path = "ladder_walk_tests.rs"]
mod tests;

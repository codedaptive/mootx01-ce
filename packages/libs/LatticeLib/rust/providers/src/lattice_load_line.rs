use model_runtime_kit::{ModelComputeUnit, ModelPlacement, WalkFailure};

use crate::lattice_classifier_load_label::LATTICE_CLASSIFIER_LOAD_LABEL;
use crate::lattice_rung_error::LatticeRungError;

pub(crate) fn lattice_load_line(
    loaded: Result<&ModelPlacement, &WalkFailure<LatticeRungError>>,
    from: ModelComputeUnit,
) -> String {
    let failure = match loaded {
        Ok(placement) => return placement.to_string(),
        Err(failure) => failure,
    };
    let text = match failure {
        WalkFailure::Refused(reason) => reason.clone(),
        WalkFailure::Failed(error) => error.text.clone(),
        WalkFailure::NoRung(reasons) => reasons.clone(),
    };
    format!("{LATTICE_CLASSIFIER_LOAD_LABEL}: every unit from {} failed: {text}", from.as_str())
}

#[cfg(test)]
#[path = "lattice_load_line_tests.rs"]
mod tests;

//! lattice_activation_failure.rs — the dream run's error for a lattice scorer
//! activation that failed.

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

use super::dream_duty_step::dream_duty_step;
use super::dream_run_error::DreamRunError;

/// GeniusLocusKit's lattice scorer activation reports its failure as text, so
/// the estate's own state, read after the failure, decides the error: an
/// estate that is not open becomes `EstateNotOpen` with its UUID and the step
/// "lattice score", as Swift's shared activation-and-batch catch does
/// (DreamCommand+PayModelBatches.swift:76-87); anything else keeps the text as
/// `LatticeScorerActivation`.
pub(super) fn lattice_activation_failure(text: String, estate: Result<(), GeniusLocusKitError>) -> DreamRunError {
    match estate {
        Err(GeniusLocusKitError::EstateNotOpen { estate_uuid }) => {
            DreamRunError::EstateNotOpen { estate_uuid, step: dream_duty_step(DutyKind::LatticeScore) }
        }
        _ => DreamRunError::LatticeScorerActivation(text),
    }
}

#[cfg(test)]
#[path = "lattice_activation_failure_tests.rs"]
mod tests;

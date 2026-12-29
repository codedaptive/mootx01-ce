//! lattice_duty_failure.rs — the dream run's error for a failed lattice-score
//! enqueue or drain.

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

use super::dream_duty_refusal::DreamDutyRefusal;
use super::dream_duty_step::dream_duty_step;
use super::dream_run_error::DreamRunError;

/// An HLC refusal becomes the lattice-score `DutyRefused`; an estate
/// that is not open becomes `EstateNotOpen` with its UUID and the step
/// "lattice score" (Swift DreamCommand+PayModelBatches.swift:85); any other error is
/// `LatticeDuty`. Each ends the run as Swift's rethrow does.
pub(super) fn lattice_duty_failure(error: GeniusLocusKitError) -> DreamRunError {
    match error {
        GeniusLocusKitError::CounterExhausted => {
            DreamRunError::DutyRefused(DreamDutyRefusal { kind: DutyKind::LatticeScore, error })
        }
        GeniusLocusKitError::EstateNotOpen { estate_uuid } => {
            DreamRunError::EstateNotOpen { estate_uuid, step: dream_duty_step(DutyKind::LatticeScore) }
        }
        other => DreamRunError::LatticeDuty(other),
    }
}

#[cfg(test)]
#[path = "lattice_duty_failure_tests.rs"]
mod tests;

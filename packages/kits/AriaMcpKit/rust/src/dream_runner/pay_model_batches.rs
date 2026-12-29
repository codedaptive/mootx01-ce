//! pay_model_batches.rs — the model-backed batches `mootx01 dream` pays
//! after its REM cycles and before its duty pass, in the order of Swift's
//! `payModelBatches`: the fact-extraction preference read, duty limits, one
//! fact-extraction batch, recall compression, then one lattice-score batch.

use std::path::Path;
use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::{drain_duty_split, DutyKind};
use genius_locus_kit::{EstateCoordinator, EstateHandle, EstatePreferenceKey, ForegroundGate, GeniusLocusKitError};

use super::dream_duty_refusal::DreamDutyRefusal;
use super::dream_run_error::DreamRunError;
use super::lattice_activation_failure::lattice_activation_failure;
use super::lattice_duty_failure::lattice_duty_failure;
use crate::runtime::{FactExtractionCycleError, TypedFactExtractionCycle};

/// Pay the dream's fact and lattice batches from the settings in `settings_dir`.
///
/// Every call first reads the estate's fact-extraction preference, as Swift
/// does (DreamCommand+PayModelBatches.swift:36-41), whether or not a fact
/// cycle is given, so a closed estate is met at that read.
///
/// The lattice-score batch and the fact-extraction status line read current
/// wall time, not the dream's injected instant, as
/// `run_one_dreaming_cycle_with_after_open` documents.
///
/// # Errors
///
/// - `CoordinatorLockPoisoned` when the coordinator lock is poisoned at the
///   preference read; nothing after it runs.
/// - `FactExtractionPreferenceRead` when the preference read fails other than
///   by a closed estate; nothing after it runs.
/// - `DutyRefused` when the HLC refuses a fact-extraction or lattice-score
///   stamp; nothing after it runs.
/// - `EstateNotOpen` when the preference read, the fact-extraction batch, the
///   lattice scorer activation, or the lattice-score enqueue or drain finds
///   the estate not open (closed, never opened, or mid-close); nothing after
///   it runs. Its step is "fact-extraction preference read" (this read),
///   "fact extraction cycle" (anything inside the fact cycle, its own
///   preference read included) or "lattice score".
/// - `LatticeScorerActivation` for every other failure to activate the
///   configured lattice scorer.
/// - `LatticeDuty` for any other lattice-score enqueue or drain error; as in
///   Swift, it ends the run.
///
/// Any other fact-extraction failure is printed to stderr and the batches go
/// on; a coordinator lock poisoned after the preference read skips the
/// lattice payment.
pub fn pay_model_batches(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    settings_dir: Option<&Path>,
    fact_cycle: Option<TypedFactExtractionCycle>,
) -> Result<(), DreamRunError> {
    #[cfg(feature = "test-seams")]
    super::record_dream_step("fact-extraction preference read");
    let (preference, gate) = {
        let coordinator = coord.lock().map_err(|error| DreamRunError::CoordinatorLockPoisoned(error.to_string()))?;
        (coordinator.provisioned_preference(handle, EstatePreferenceKey::FactExtraction), coordinator.foreground_gate())
    };
    preference.map_err(|error| preference_read_failure(FactExtractionCycleError::from_preference_read(error)))?;
    crate::runtime::configure_duty_limits_from_settings(coord, handle, settings_dir);
    if let Some(fact_cycle) = fact_cycle {
        pay_fact_batch(coord, handle, &fact_cycle)?;
    }
    crate::runtime::activate_recall_compression_from_settings(handle, settings_dir);
    #[cfg(feature = "test-seams")]
    super::record_dream_step("lattice score");
    if crate::runtime::activate_lattice_scorer_from_settings(coord, handle, settings_dir)
        .map_err(|text| lattice_activation_failure(text, lattice_estate_state(coord, handle)))?
    {
        let now_ms = substrate_types::epoch_millis::epoch_millis_from_secs(super::wall_now_epoch_secs());
        pay_lattice_batch(coord, &gate, handle, now_ms)?;
    }
    Ok(())
}

/// The dream's error for a failed fact-extraction preference read: a closed
/// estate keeps its step, and any other failure ends the run with its text.
fn preference_read_failure(error: FactExtractionCycleError) -> DreamRunError {
    match error {
        FactExtractionCycleError::EstateNotOpen { estate_uuid, step } => DreamRunError::EstateNotOpen { estate_uuid, step },
        FactExtractionCycleError::Failed(text) => DreamRunError::FactExtractionPreferenceRead(text),
        // `from_preference_read` never builds it: only a duty stamp is refused.
        FactExtractionCycleError::CounterExhausted => DreamRunError::FactExtractionPreferenceRead(error.to_string()),
    }
}

/// The estate's state after a failed lattice scorer activation. The
/// activation has released the coordinator lock by now; a poisoned lock reads
/// as open, so the failure keeps its activation text.
fn lattice_estate_state(coord: &Mutex<EstateCoordinator>, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
    coord.lock().map_or(Ok(()), |coord| coord.estate_for(handle).map(|_| ()))
}

/// Run one fact-extraction batch and log its outcome and the work status.
fn pay_fact_batch(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    fact_cycle: &TypedFactExtractionCycle,
) -> Result<(), DreamRunError> {
    #[cfg(feature = "test-seams")]
    super::record_dream_step("fact extraction cycle");
    match fact_cycle() {
        Ok(settled) => eprintln!("mootx01 dream: fact extraction batch complete — {settled} source(s) settled"),
        Err(FactExtractionCycleError::CounterExhausted) => {
            return Err(DreamRunError::DutyRefused(DreamDutyRefusal {
                kind: DutyKind::FactExtraction,
                error: GeniusLocusKitError::CounterExhausted,
            }));
        }
        // A closed estate ends the batches: no later batch can reach it, and
        // the caller prints the closed-estate line (GENIUSLOCUSKIT_SPEC B-2).
        Err(FactExtractionCycleError::EstateNotOpen { estate_uuid, step }) => {
            return Err(DreamRunError::EstateNotOpen { estate_uuid, step });
        }
        Err(FactExtractionCycleError::Failed(text)) => {
            eprintln!("mootx01 dream: fact extraction cycle failed: {text}");
        }
    }
    if let Ok(coord) = coord.lock() {
        let now_ms = substrate_types::epoch_millis::epoch_millis_from_secs(super::wall_now_epoch_secs());
        if let Ok(status) = coord.fact_extraction_work_status(handle, now_ms) {
            eprintln!("mootx01 dream: fact extraction — {}", status.detail());
        }
    }
    Ok(())
}

fn pay_lattice_batch(
    coord: &Mutex<EstateCoordinator>,
    gate: &ForegroundGate,
    handle: &EstateHandle,
    now_ms: i64,
) -> Result<(), DreamRunError> {
    let kind = DutyKind::LatticeScore;
    let Ok(queued) = coord.lock().map(|c| c.enqueue_duty(handle, kind, now_ms)) else {
        return Ok(());
    };
    queued.map_err(lattice_duty_failure)?;
    let Some(drained) = drain_duty_split(coord, gate, handle, kind, now_ms, |_, _| ()) else {
        return Ok(());
    };
    let (report, ()) = drained.map_err(lattice_duty_failure)?;
    if report.jobs_run > 0 {
        eprintln!("mootx01 dream: {} — {} paid, {} remaining", kind.wire_name(), report.units_paid, report.remaining_debt);
    }
    Ok(())
}

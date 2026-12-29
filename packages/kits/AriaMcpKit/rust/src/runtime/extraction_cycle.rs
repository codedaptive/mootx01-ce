use std::sync::Arc;
use genius_locus_kit::brain::duty_queue::{DutyClaim, DutyKind};
use super::{wait_for_retry, CycleClock, FactExtractionCycleError, TypedFactExtractionCycle};

pub(super) fn extraction_cycle(
    extractor: Arc<dyn fact_extraction_kit::contract::FactExtractor>,
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
    settle: bool,
    clock: CycleClock,
) -> Option<TypedFactExtractionCycle> {
    // Derive the recipe ID from the extractor's spec. Format is the cross-port
    // contract: "<provider_id>:<model_id>:<model_version>". A recipe change
    // clears bit 28 on all drawers estate-wide so the full corpus is
    // re-extracted against the new model.
    let spec = extractor.spec();
    let recipe_id = format!(
        "{}:{}:{}",
        spec.provider_id, spec.model_id, spec.model_version
    );

    let fact_coord = Arc::clone(coord);
    let fact_handle = handle;
    let cycle: TypedFactExtractionCycle = Arc::new(move || {
      let mut settled = 0;
      let mut lease_waits = 0;
      loop {
        let now_ms = (clock.now_ms)();
        let mut coord = fact_coord.lock().map_err(FactExtractionCycleError::lock_poisoned)?;
        let setting = coord
            .provisioned_preference(&fact_handle, genius_locus_kit::EstatePreferenceKey::FactExtraction)
            .map_err(FactExtractionCycleError::from_cycle_preference_read)?;
        if setting == genius_locus_kit::EstatePreferenceValue::Off {
            return Ok(settled);
        }
        coord
            .activate_fact_extractor(Arc::clone(&extractor), &recipe_id, &fact_handle)
            .map_err(FactExtractionCycleError::from_glk)?;
        coord
            .enqueue_duty(&fact_handle, DutyKind::FactExtraction, now_ms)
            .map_err(FactExtractionCycleError::from_glk)?;
        match coord.claim_duty(&fact_handle, DutyKind::FactExtraction, now_ms)
            .map_err(FactExtractionCycleError::from_glk)? {
            DutyClaim::Settled(report) if report.lease_held && settle && lease_waits < 4 => {
                lease_waits += 1;
                drop(coord);
                (clock.sleep)(std::time::Duration::from_secs_f64(queuekit::DRAIN_LEASE_TTL_SECS + 1.0));
                continue;
            }
            DutyClaim::Settled(_) => {
                if !settle { return Ok(settled); }
            }
            DutyClaim::Work(work) => {
                let gate = coord.foreground_gate();
                drop(coord);
                let output = work.run(&gate);
                coord = fact_coord.lock().map_err(FactExtractionCycleError::lock_poisoned)?;
                let report = coord.commit_duty(&fact_handle, output, now_ms)
                    .map_err(FactExtractionCycleError::from_glk)?;
                let completed = report.units_paid as i64;
                settled += completed;
                if !settle { return Ok(settled); }
                eprintln!("mootx01 drain: fact-extraction — {completed} paid, {} remaining", report.remaining_debt);
                if report.made_progress && report.remaining_debt > 0 { continue; }
                if report.made_progress { return Ok(settled); }
            }
        }
        if !wait_for_retry(coord, &fact_handle, now_ms, &clock)? { return Ok(settled); }
      }
    });
    Some(cycle)
}

use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{
    EstateCoordinator, EstateHandle, EstatePreferenceKey, EstatePreferenceValue, GeniusLocusKitError,
    VerbDispatchError,
};

use super::duty_failure_line::duty_failure_line;
use super::fact_cycle_slot::FactCycleSlot;
use super::worker_body::WorkerBody;
use super::{fact_cycle_pass, fact_extraction_log_line};
use crate::dispatch::wall_now;
use crate::runtime::FactExtractionCycleError;

pub(super) fn fact_worker_body(
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    slot: FactCycleSlot,
    secret: Option<String>,
) -> WorkerBody {
    let mut last_remaining = None;
    Box::new(move || {
        let Some(result) = fact_cycle_pass::fact_cycle_pass(&slot) else {
            return match coord.lock() {
                Ok(c) if matches!(c.estate_for(&handle), Err(GeniusLocusKitError::EstateNotOpen { .. })) => {
                    ControlFlow::Break(())
                }
                _ => ControlFlow::Continue(()),
            };
        };
        match result {
            Ok(settled) => report_pass(&coord, &handle, settled, &mut last_remaining, secret.as_deref()),
            Err(FactExtractionCycleError::EstateNotOpen { .. }) => ControlFlow::Break(()),
            Err(e) => {
                eprintln!("{}", duty_failure_line(DutyKind::FactExtraction, &e.to_string(), secret.as_deref()));
                ControlFlow::Continue(())
            }
        }
    })
}

fn report_pass(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    settled: i64,
    last_remaining: &mut Option<usize>,
    secret: Option<&str>,
) -> ControlFlow<()> {
    let guard = coord.lock();
    let enabled = match guard.as_ref().map(|c| c.provisioned_preference(handle, EstatePreferenceKey::FactExtraction)) {
        Ok(Err(VerbDispatchError::EstateNotOpen { .. })) => return ControlFlow::Break(()),
        Ok(Ok(setting)) => setting != EstatePreferenceValue::Off,
        _ => true,
    };
    let mut closed = false;
    let now_ms = wall_now();
    let line = fact_extraction_log_line::fact_extraction_log_line(settled, enabled, last_remaining, secret, || {
        let c = guard.map_err(|e| e.to_string())?;
        match c.duty_debt_status(handle, DutyKind::FactExtraction, now_ms) {
            Err(GeniusLocusKitError::EstateNotOpen { .. }) => {
                closed = true;
                Err(String::new())
            }
            debt => debt.map_err(|e| e.to_string()),
        }
    });
    if closed {
        return ControlFlow::Break(());
    }
    if let Some(line) = line {
        eprintln!("{line}");
    }
    ControlFlow::Continue(())
}

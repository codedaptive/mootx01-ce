use std::sync::Mutex;

use genius_locus_kit::brain::duty_queue::{drain_duty_split, DutyKind};
use genius_locus_kit::{EstateCoordinator, EstateHandle, GeniusLocusKitError};

use super::dream_duty_refusal::DreamDutyRefusal;
use super::dream_duty_step::dream_duty_step;
use super::dream_run_error::DreamRunError;

pub fn pay_dream_duties(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    kinds: &[DutyKind],
    now_ms: i64,
) -> Result<(), DreamRunError> {
    let gate = coord.lock().map_err(|e| DreamRunError::CoordinatorLockPoisoned(e.to_string()))?.foreground_gate();
    for &kind in kinds {
        #[cfg(feature = "test-seams")]
        super::record_dream_step(dream_duty_step(kind));
        let queued = coord
            .lock()
            .map_err(|e| DreamRunError::CoordinatorLockPoisoned(e.to_string()))?
            .enqueue_duty(handle, kind, now_ms);
        match queued {
            Err(GeniusLocusKitError::CounterExhausted) => return Err(refused(kind)),
            Err(GeniusLocusKitError::EstateNotOpen { estate_uuid }) => {
                return Err(DreamRunError::EstateNotOpen { estate_uuid, step: dream_duty_step(kind) });
            }
            Err(error) => {
                eprintln!("mootx01 dream: {} enqueue error: {error:?}", kind.wire_name());
                continue;
            }
            Ok(_) => {}
        }
        let drained = drain_duty_split(coord, &gate, handle, kind, now_ms, |_, _| ())
            .ok_or_else(|| DreamRunError::CoordinatorLockPoisoned("coordinator lock poisoned".to_owned()))?;
        match drained {
            Err(GeniusLocusKitError::CounterExhausted) => return Err(refused(kind)),
            Err(GeniusLocusKitError::EstateNotOpen { estate_uuid }) => {
                return Err(DreamRunError::EstateNotOpen { estate_uuid, step: dream_duty_step(kind) });
            }
            Err(error) => eprintln!("mootx01 dream: {} error: {error:?}", kind.wire_name()),
            Ok((report, ())) if report.jobs_run > 0 => eprintln!(
                "mootx01 dream: {} — {} paid, {} remaining",
                kind.wire_name(), report.units_paid, report.remaining_debt
            ),
            Ok(_) => {}
        }
    }
    Ok(())
}

fn refused(kind: DutyKind) -> DreamRunError {
    DreamRunError::DutyRefused(DreamDutyRefusal { kind, error: GeniusLocusKitError::CounterExhausted })
}

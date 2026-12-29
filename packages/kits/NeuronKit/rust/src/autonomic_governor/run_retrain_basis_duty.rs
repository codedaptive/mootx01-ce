use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::{drain_duty_split, DutyKind, RetrainBasisReason};
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::retrain_basis_duty_run::RetrainBasisDutyRun;

pub(crate) fn run_retrain_basis_duty(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    reason: RetrainBasisReason,
    now_millis: i64,
    label: &str,
) -> RetrainBasisDutyRun {
    let gate = {
        let Ok(guard) = coord.lock() else {
            return RetrainBasisDutyRun::Poisoned;
        };
        if let Err(error) = guard.enqueue_retrain_basis(handle, reason, now_millis) {
            return RetrainBasisDutyRun::DutyFailed(error);
        }
        guard.foreground_gate()
    };
    let report = match drain_duty_split(coord, &gate, handle, DutyKind::RetrainBasis, now_millis, |_, _| ()) {
        None => return RetrainBasisDutyRun::Poisoned,
        Some(Err(error)) => return RetrainBasisDutyRun::DutyFailed(error),
        Some(Ok((report, ()))) => report,
    };
    if report.lease_held {
        eprintln!(
            "AutonomicGovernor: {label} basis-retrain skipped (claim lease held elsewhere); baseline not advanced"
        );
        return RetrainBasisDutyRun::Skipped;
    }
    if report.jobs_run == 0 {
        eprintln!(
            "AutonomicGovernor: {label} basis-retrain skipped (no retrain job ran: the drain stood down, yielded to foreground work or claimed nothing); baseline not advanced"
        );
        return RetrainBasisDutyRun::Skipped;
    }
    RetrainBasisDutyRun::Ran(report.retrain_outcome)
}

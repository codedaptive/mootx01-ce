use super::{DutyDrainReport, DutyRetrainOutcome};

pub(crate) fn duty_drain_report_settle_total(total: DutyDrainReport, pass: &DutyDrainReport) -> DutyDrainReport {
    DutyDrainReport {
        kind: pass.kind,
        jobs_run: total.jobs_run + pass.jobs_run,
        units_paid: total.units_paid + pass.units_paid,
        refused: total.refused + pass.refused,
        skipped_inadmissible: total.skipped_inadmissible + pass.skipped_inadmissible,
        remaining_debt: pass.remaining_debt,
        made_progress: total.made_progress || pass.made_progress,
        lease_held: pass.lease_held,
        retrain_outcome: match pass.retrain_outcome {
            DutyRetrainOutcome::NoRetrainRan => total.retrain_outcome,
            ran => ran,
        },
    }
}

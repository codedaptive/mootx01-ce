use genius_locus_kit::brain::duty_queue::{DutyDrainReport, DutyRetrainOutcome};

pub(super) const DEGRADED: &str = "basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed";

pub(crate) fn basis_retrain_outcome_line(report: &DutyDrainReport) -> Option<String> {
    match report.retrain_outcome {
        DutyRetrainOutcome::Completed => Some("mootx01 drain: basis retrain complete".to_owned()),
        DutyRetrainOutcome::Degraded => Some(format!("mootx01 drain: {DEGRADED}")),
        DutyRetrainOutcome::NoRetrainRan => None,
    }
}

#[cfg(test)]
#[path = "basis_retrain_outcome_tests.rs"]
mod tests;

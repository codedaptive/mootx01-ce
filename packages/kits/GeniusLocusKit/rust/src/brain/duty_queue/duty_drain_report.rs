use super::{DutyKind, DutyRetrainOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DutyDrainReport {
    pub kind: DutyKind,
    pub jobs_run: usize,
    pub units_paid: usize,
    pub refused: usize,
    pub skipped_inadmissible: usize,
    pub remaining_debt: usize,
    pub made_progress: bool,
    pub lease_held: bool,
    pub retrain_outcome: DutyRetrainOutcome,
}

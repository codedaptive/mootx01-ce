use super::DutyRetrainOutcome;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct DutyPaid {
    pub(super) units: usize,
    pub(super) advanced: bool,
    pub(super) refused: usize,
    pub(super) skipped: usize,
    pub(super) facts_filed: usize,
    pub(super) gave_way: bool,
    pub(super) retrain_outcome: DutyRetrainOutcome,
}

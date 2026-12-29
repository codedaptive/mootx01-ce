#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DutyRetrainOutcome {
    Completed,
    Degraded,
    #[default]
    NoRetrainRan,
}

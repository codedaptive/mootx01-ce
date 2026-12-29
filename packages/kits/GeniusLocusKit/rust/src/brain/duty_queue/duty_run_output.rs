use super::{DutyKind, DutyModelOutcome};

/// What a duty's model phase left for `commit_duty`; dropping it uncommitted releases the claim
/// lease and leaves the jobs in flight for the next mount's reclaim.
pub struct DutyRunOutput {
    pub(super) kind: DutyKind,
    pub(super) jobs: Vec<queuekit::JobId>,
    pub(super) lease: Option<queuekit::QueueCheckpointLease>,
    pub(super) outcome: DutyModelOutcome,
}

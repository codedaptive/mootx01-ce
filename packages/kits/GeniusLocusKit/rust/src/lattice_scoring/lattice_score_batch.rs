use super::{LatticeScoreBatchReport, LatticeScoreItem};
use crate::local_execution_eligibility::LocalExecutionRequest;
use queuekit::QueueCheckpointLease;

pub(crate) struct LatticeScoreBatch {
    pub(crate) items: Vec<LatticeScoreItem>,
    pub(crate) report: LatticeScoreBatchReport,
    pub(crate) request: LocalExecutionRequest,
    pub(crate) now_millis: i64,
    pub(crate) _lease: QueueCheckpointLease,
}

use std::sync::Arc;

use super::{DutyKind, DutyModelPhase};

/// A claimed duty batch: its jobs, its claim lease, the estate and queue files its writes commit
/// to, and what its model phase needs, owned.
pub struct DutyWork {
    pub(super) kind: DutyKind,
    pub(super) jobs: Vec<queuekit::JobId>,
    pub(super) lease: Option<queuekit::QueueCheckpointLease>,
    pub(super) estate_storage: Option<Arc<dyn persistence_kit::Storage>>,
    pub(super) queue_checkpoints: Option<queuekit::QueueCheckpointStore>,
    pub(super) wal_pages: i64,
    pub(super) phase: DutyModelPhase,
}

impl DutyWork {
    /// The duty this work pays.
    pub fn kind(&self) -> DutyKind {
        self.kind
    }
}

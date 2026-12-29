//! `CommunityTransferCoordinatorTestAccess`: the coordinator's state lock and
//! job start for tests outside the crate. The methods are crate-private on the
//! coordinator; this trait has the same names, so a test body calls
//! `coordinator.start_job(..)` with the trait in scope.

use crate::community::transfer::transfer_state::TransferState;
use crate::community::transfer::CommunityTransferCoordinator;

pub trait CommunityTransferCoordinatorTestAccess {
    /// `change` run under the state lock, or `None` when the lock is poisoned.
    fn with_state<R>(&self, change: impl FnOnce(&mut TransferState) -> R) -> Option<R>;
    /// Records the job's start, or its cancel when one was asked; true when
    /// the body may write.
    fn start_job(&self, job_id: &str, total: Option<usize>) -> bool;
}

impl CommunityTransferCoordinatorTestAccess for CommunityTransferCoordinator {
    fn with_state<R>(&self, change: impl FnOnce(&mut TransferState) -> R) -> Option<R> {
        CommunityTransferCoordinator::with_state(self, change)
    }

    fn start_job(&self, job_id: &str, total: Option<usize>) -> bool {
        CommunityTransferCoordinator::start_job(self, job_id, total)
    }
}

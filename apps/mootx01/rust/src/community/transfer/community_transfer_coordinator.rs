//! `CommunityTransferCoordinator`: the transfer family's estate, job runner,
//! layout directory, clock and state lock, and the steps the endpoints share
//! (taking the lock, reading the clock). Each endpoint and each job body is
//! its own `impl` file beside this one. Each job transition (`start_job`,
//! `finish_job`, `job_cancel`) reads or sets the cancel request and writes
//! the record in one lock section.
//!
//! Its tests are the Swift twins in
//! tests/integration/community_transfer/community_transfer_coordinator.rs; the
//! helpers they share with the other endpoint tests are in
//! test_support/community/transfer/.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::community_transfer_estate::CommunityTransferEstate;
use super::load_jobs::load_jobs;
use super::transfer_job_runner::TransferJobRunner;
use super::transfer_state::TransferState;

/// Serves the nine transfer endpoints (Swift `CommunityTransferCoordinator`).
/// Plans live in memory only; jobs live in `transfer-jobs.json` in the layout
/// directory, saved after every transition. The state lock is never held
/// across an estate call or `runner.run`, so a job can run inline and a
/// cancel can arrive while a job is writing. A clone shares the same state;
/// each submitted job body runs on one.
#[derive(Clone)]
pub struct CommunityTransferCoordinator {
    pub(super) estate: Arc<dyn CommunityTransferEstate>,
    pub(super) runner: Arc<dyn TransferJobRunner>,
    pub(super) layout_dir: PathBuf,
    clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    state: Arc<Mutex<TransferState>>,
}

impl CommunityTransferCoordinator {
    /// Loads the jobs `layout_dir` holds; `clock` gives now in epoch
    /// milliseconds.
    pub fn new(
        estate: Arc<dyn CommunityTransferEstate>,
        runner: Arc<dyn TransferJobRunner>,
        layout_dir: PathBuf,
        clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Self {
        let state = TransferState {
            jobs: load_jobs(&layout_dir),
            plans: Default::default(),
            cancel_requested: Default::default(),
        };
        Self { estate, runner, layout_dir, clock, state: Arc::new(Mutex::new(state)) }
    }

    pub(super) fn now_ms(&self) -> i64 {
        (self.clock)()
    }

    /// `change` run under the state lock, or `None` when the lock is
    /// poisoned; each endpoint answers that with its failure.
    pub(crate) fn with_state<R>(&self, change: impl FnOnce(&mut TransferState) -> R) -> Option<R> {
        self.state.lock().ok().map(|mut state| change(&mut state))
    }
}

//! `TransferJobRunner`: where an execute's job body runs.
//!
//! No test file of its own: a trait with no behaviour. `ThreadJobRunner` is
//! the production form (tests/integration/community_transfer/thread_job_runner.rs); the coordinator's tests
//! use `InlineRunner` and `HeldRunner` in test_support/community/transfer/.

/// Runs a submitted job. The coordinator holds no lock while it calls `run`,
/// so a runner may run the job before `run` returns.
pub trait TransferJobRunner: Send + Sync {
    fn run(&self, job: Box<dyn FnOnce() + Send>);
}

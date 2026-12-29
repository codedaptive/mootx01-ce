//! `ThreadJobRunner`: runs each transfer job on a thread of its own.

use super::transfer_job_runner::TransferJobRunner;

/// The daemon's runner: one detached thread per job, so a long import or
/// export never holds up the tool call that submitted it.
pub struct ThreadJobRunner;

impl TransferJobRunner for ThreadJobRunner {
    fn run(&self, job: Box<dyn FnOnce() + Send>) {
        std::thread::spawn(job);
    }
}

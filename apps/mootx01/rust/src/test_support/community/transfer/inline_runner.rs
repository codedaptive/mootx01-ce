//! `InlineRunner`: a job runner that runs each job at once, on the caller.

use crate::community::transfer::TransferJobRunner;

pub struct InlineRunner;
impl TransferJobRunner for InlineRunner {
    fn run(&self, job: Box<dyn FnOnce() + Send>) { job(); }
}

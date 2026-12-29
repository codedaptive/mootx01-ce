//! `HeldRunner`: a job runner that holds each job until `release_all`.

use std::sync::Mutex;

use crate::community::transfer::TransferJobRunner;

#[derive(Default)]
pub struct HeldRunner(Mutex<Vec<Box<dyn FnOnce() + Send>>>);
impl HeldRunner {
    pub fn release_all(&self) {
        let jobs = std::mem::take(&mut *self.0.lock().unwrap());
        for job in jobs { job(); }
    }
}
impl TransferJobRunner for HeldRunner {
    fn run(&self, job: Box<dyn FnOnce() + Send>) { self.0.lock().unwrap().push(job); }
}

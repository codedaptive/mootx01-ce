use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use super::Job;

pub(super) struct Lane {
    pub(super) held: Arc<AtomicUsize>,
    pub(super) jobs: Mutex<Option<Sender<Job>>>,
    pub(super) runner: Mutex<Option<JoinHandle<()>>>,
}

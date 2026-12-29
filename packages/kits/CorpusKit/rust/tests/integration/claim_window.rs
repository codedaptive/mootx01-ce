use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, atomic::{AtomicBool, Ordering}};
use std::thread::ThreadId;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use corpus_kit::DrainClaimSite;
use queuekit::DrainLease;

use crate::claim_gate_stand_in::ClaimGateStandIn;

pub(super) const TIMEOUT: Duration = Duration::from_secs(30);
pub(super) type Sample = ((usize, usize), bool);
pub(super) type Sampler = Box<dyn Fn() -> Sample + Send + Sync>;

#[derive(Default)]
struct WindowState {
    worker: Option<ThreadId>,
    sampler: Option<Sampler>,
    samples: Vec<Sample>,
}

#[derive(Default)]
pub(super) struct Window {
    armed: AtomicBool,
    state: Mutex<WindowState>,
    changed: Condvar,
}

impl Window {
    pub(super) fn gate(self: &Arc<Self>) -> Arc<ClaimGateStandIn> {
        let observer = Arc::downgrade(self);
        Arc::new(ClaimGateStandIn::with_sampler(Box::new(move || {
            let observer = observer.upgrade().unwrap();
            let mut state = observer.state.lock().unwrap();
            if state.worker == Some(std::thread::current().id()) {
                let sample = (state.sampler.as_ref().unwrap())();
                state.samples.push(sample);
                observer.changed.notify_all();
            }
            false
        })))
    }

    pub(super) fn hook(self: &Arc<Self>, gate: &Arc<ClaimGateStandIn>, site: DrainClaimSite)
        -> Arc<dyn Fn(DrainClaimSite) + Send + Sync> {
        let window = self.clone();
        let gate = gate.clone();
        Arc::new(move |at| {
            if at == site && window.armed.swap(false, Ordering::SeqCst) {
                gate.close();
                window.state.lock().unwrap().worker = Some(std::thread::current().id());
                window.changed.notify_all();
            }
        })
    }

    pub(super) fn observe(&self, sampler: Sampler) {
        self.state.lock().unwrap().sampler = Some(sampler);
        self.armed.store(true, Ordering::SeqCst);
    }

    pub(super) fn wait(&self, require_free_lease: bool, min_samples: usize) -> (bool, Vec<Sample>) {
        let (state, _) = self.changed.wait_timeout_while(
            self.state.lock().unwrap(), TIMEOUT, |state| {
                state.worker.is_none() || state.samples.len() < min_samples
                    || (require_free_lease && state.samples.last().unwrap().1)
            },
        ).unwrap();
        (state.worker.is_some(), state.samples.clone())
    }

    pub(super) fn samples(&self) -> Vec<Sample> {
        self.state.lock().unwrap().samples.clone()
    }
}

pub(super) fn probe(path: &str, stream: &str) -> DrainLease {
    DrainLease::new(Path::new(path).parent().unwrap(), stream, "probe-owner".into())
}

pub(super) fn held(lease: &DrainLease) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    lease.is_held_by_other(now)
}

use std::sync::{mpsc, Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

use corpus_kit::CorpusContentEngine;
use queuekit::QueueClaimGate;

#[derive(Default)]
pub(super) struct ClaimGateStandIn {
    state: Mutex<(bool, u64, Vec<(bool, bool)>, u64, Option<u64>)>,
    changed: Condvar,
    sampler: Option<Box<dyn Fn() -> bool + Send + Sync>>,
    reopen_after_reply: Mutex<Option<Weak<CorpusContentEngine>>>,
}

impl QueueClaimGate for ClaimGateStandIn {
    fn may_claim(&self) -> bool {
        let mut state = self.state.lock().unwrap();
        let worker = std::thread::current().name() == Some("corpus-content-drain");
        if let Some(sampler) = &self.sampler {
            state.2.push((sampler(), worker));
        }
        state.1 += 1;
        if worker { state.3 += 1; }
        let answer = state.0 && (!worker || state.4.map_or(true, |start| (state.3 - start) % 2 == 1));
        if worker && !answer {
            let mut reopen = self.reopen_after_reply.lock().unwrap();
            if reopen.as_ref().and_then(Weak::upgrade).is_some_and(|engine| {
                engine.ingest_queue_depth().unwrap().1 == 0
            }) {
                *reopen = None;
                state.0 = true;
            }
        }
        self.changed.notify_all();
        answer
    }
}

impl ClaimGateStandIn {
    pub(super) fn open_from_start() -> Self {
        Self { state: Mutex::new((true, 0, Vec::new(), 0, None)), ..Self::default() }
    }

    pub(super) fn with_sampler(sampler: Box<dyn Fn() -> bool + Send + Sync>) -> Self {
        Self { sampler: Some(sampler), ..Self::default() }
    }

    pub(super) fn samples(&self) -> Vec<bool> {
        self.state.lock().unwrap().2.iter().map(|&(held, _)| held).collect()
    }

    /// Returns the samples taken on the content drain worker's thread, in order.
    pub(super) fn worker_samples(&self) -> Vec<bool> {
        self.state.lock().unwrap().2.iter().filter(|&&(_, worker)| worker).map(|&(held, _)| held).collect()
    }

    pub(super) fn close(&self) -> u64 {
        let mut state = self.state.lock().unwrap();
        state.0 = false;
        state.1
    }

    /// Closes the gate and returns the content drain worker's ask count at the close.
    pub(super) fn close_for_worker(&self) -> u64 {
        let mut state = self.state.lock().unwrap();
        state.0 = false;
        state.3
    }

    pub(super) fn asks(&self) -> u64 {
        self.state.lock().unwrap().1
    }

    pub(super) fn wait_for_asks(&self, at_least: u64, timeout: Duration) {
        let (state, _) = self.changed.wait_timeout_while(
            self.state.lock().unwrap(), timeout, |state| state.1 < at_least,
        ).unwrap();
        assert!(state.1 >= at_least, "gate was asked {} times, expected {at_least}", state.1);
    }

    pub(super) fn worker_asks(&self) -> u64 {
        self.state.lock().unwrap().3
    }

    pub(super) fn wait_for_worker_asks(&self, at_least: u64, timeout: Duration) {
        let (state, _) = self.changed.wait_timeout_while(
            self.state.lock().unwrap(), timeout, |state| state.3 < at_least,
        ).unwrap();
        assert!(state.3 >= at_least, "worker asked {} times, expected {at_least}", state.3);
    }

    pub(super) fn alternate_worker_asks(&self) -> u64 {
        let mut state = self.state.lock().unwrap();
        let start = state.3;
        state.4 = Some(start);
        state.0 = true;
        start
    }

    pub(super) fn open(&self) {
        let mut state = self.state.lock().unwrap();
        state.4 = None;
        state.0 = true;
    }

    pub(super) fn wait_for_lease_reentry_after_reply(
        self: &Arc<Self>, engine: &Arc<CorpusContentEngine>, timeout: Duration,
    ) {
        let (entered, reentry) = mpsc::channel();
        let gate = self.clone();
        engine.set_drain_lease_observer(Some(Arc::new(move |observation| {
            if observation.holding_entries != 0 {
                gate.close();
                entered.send(observation).unwrap();
            }
        })));
        *self.reopen_after_reply.lock().unwrap() = Some(Arc::downgrade(engine));
        let observation = reentry.recv_timeout(timeout).expect("worker did not re-enter holding after reply");
        engine.set_drain_lease_observer(None);
        assert_eq!(observation.holding_entries, 1);
        assert_eq!(observation.reclaim_runs, 1);
        assert_eq!(observation.reclaimed_jobs, 0);
    }

    pub(super) fn wait_until_drained(&self, depth: impl Fn() -> (usize, usize)) {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let next = self.asks() + 1;
            if depth() == (0, 0) {
                return;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            assert!(!remaining.is_zero(), "queue did not drain within 30 seconds");
            self.wait_for_asks(next, remaining);
        }
    }
}

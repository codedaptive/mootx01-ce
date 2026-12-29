use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serving_lib::{GateLivenessFailure, GateLivenessMonitor};

pub struct MonitorFixture {
    pub monitor: Arc<GateLivenessMonitor>,
    pub offset: Arc<Mutex<Duration>>,
    pub reports: Arc<Mutex<Vec<GateLivenessFailure>>>,
}

impl MonitorFixture {
    pub fn new() -> Self {
        let base = Instant::now();
        let offset = Arc::new(Mutex::new(Duration::ZERO));
        let reports = Arc::new(Mutex::new(Vec::new()));
        let clock_offset = Arc::clone(&offset);
        let captured_reports = Arc::clone(&reports);
        let monitor = GateLivenessMonitor::new(
            Duration::from_secs(900),
            Arc::new(move || base + *clock_offset.lock().unwrap()),
            Arc::new(move |failure| captured_reports.lock().unwrap().push(failure)),
        );
        Self { monitor, offset, reports }
    }

    pub fn at(&self, offset: Duration) {
        *self.offset.lock().unwrap() = offset;
    }

    pub fn reported(&self) -> Vec<GateLivenessFailure> {
        self.reports.lock().unwrap().clone()
    }
}

pub fn failure(stalled_secs: u64, max_concurrent: usize, max_queued: usize) -> GateLivenessFailure {
    GateLivenessFailure {
        bound: Duration::from_secs(900),
        stalled_for: Duration::from_secs(stalled_secs),
        max_concurrent,
        max_queued,
    }
}

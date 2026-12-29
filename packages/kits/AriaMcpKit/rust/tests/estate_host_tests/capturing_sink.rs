//! `CapturingSink`: an Intellectus sink that keeps every sample for the first-tick test.

use std::sync::Mutex;

use intellectus_lib::{StatSample, StatsSink};

/// Keeps every Intellectus sample the process emits. The test reads only the
/// samples of its own estate, selected by metric name and estate tag.
pub(super) struct CapturingSink {
    pub(super) samples: Mutex<Vec<StatSample>>,
    pub(super) changed: std::sync::Condvar,
}

impl CapturingSink {
    pub(super) fn new() -> Self {
        Self { samples: Mutex::new(Vec::new()), changed: std::sync::Condvar::new() }
    }

    pub(super) fn all_samples(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
        self.changed.notify_all();
    }
}

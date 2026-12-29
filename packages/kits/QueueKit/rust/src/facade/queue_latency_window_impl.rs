// impl QueueLatencyWindow: append a sample and read a percentile of the window.

use super::QueueLatencyWindow;

impl QueueLatencyWindow {
    pub fn new(capacity: usize) -> Self {
        QueueLatencyWindow {
            samples: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn append(&mut self, ms: f64) {
        self.samples.push(ms);
        if self.samples.len() > self.capacity {
            self.samples.remove(0);
        }
    }

    /// Returns the p-th percentile (0–100) of the current window.
    /// Returns 0 when empty or when `p` is non-finite / out of range.
    ///
    /// The range guard runs before the index is computed, so a NaN or
    /// out-of-range `p` never reaches the float-to-index cast.
    pub fn percentile(&self, p: f64) -> f64 {
        if !p.is_finite() || p < 0.0 || p > 100.0 {
            return 0.0;
        }
        if self.samples.is_empty() {
            return 0.0;
        }
        let mut sorted = self.samples.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx = ((p / 100.0) * (sorted.len() as f64 - 1.0)) as usize;
        sorted[idx.min(sorted.len() - 1)]
    }
}

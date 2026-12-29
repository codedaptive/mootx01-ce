//! `PersistenceStatsSink`'s inherent methods: `new`, the test-seam refusal counters,
//! and the once-per-condition not-open refusal logger with its line.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use crate::store::StatsStore;

use super::log_line::log_line;
use super::PersistenceStatsSink;

/// The one stderr line logged per not-open refusal condition. Byte-identical to
/// the Swift port's line.
const NOT_OPEN_REFUSAL_LINE: &str =
    "PersistenceStatsSink: StatsStore refused the sample: not open; samples are dropped until the store is opened";

impl PersistenceStatsSink {
    /// Create a `PersistenceStatsSink`.
    ///
    /// - `store`:       The `StatsStore` to write samples to. Open it before samples
    ///                  arrive: until then (and after it is closed) every sample is
    ///                  dropped as a not-open refusal, logged once per condition.
    /// - `dropbox_id`:  Identifies this consumer in the stats store rows.
    pub fn new(store: Arc<StatsStore>, dropbox_id: String) -> Self {
        PersistenceStatsSink {
            store,
            dropbox_id,
            not_open_refusals: AtomicU64::new(0),
            not_open_refusal_logs: AtomicU64::new(0),
            refusal_logged: AtomicBool::new(false),
        }
    }

    /// Number of samples dropped because the store returned the not-open refusal.
    /// Test seam read by the integration tests in `tests/integration/sink_tests.rs`;
    /// compiled only with the `test-seams` feature (and this crate's test builds), so
    /// production builds carry no unused accessor.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn not_open_refusals(&self) -> u64 {
        self.not_open_refusals.load(Ordering::SeqCst)
    }

    /// Number of not-open refusal lines logged (one per refusal condition).
    /// Test seam, compiled like `not_open_refusals`.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn not_open_refusal_logs(&self) -> u64 {
        self.not_open_refusal_logs.load(Ordering::SeqCst)
    }

    /// Count one not-open refusal; log the refusal line only when it opens a new
    /// condition (`swap` makes the first refusal the single logger even when
    /// several threads are refused at once).
    pub(super) fn note_not_open_refusal(&self) {
        self.not_open_refusals.fetch_add(1, Ordering::SeqCst);
        if !self.refusal_logged.swap(true, Ordering::SeqCst) {
            self.not_open_refusal_logs.fetch_add(1, Ordering::SeqCst);
            log_line(format_args!("{NOT_OPEN_REFUSAL_LINE}"));
        }
    }
}

// estate_performance_health_duty/estate_performance_health_duty_impl.rs
//
// Inherent impl of `EstatePerformanceHealthDuty`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use intellectus_lib::{report, StatSample};
use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use uuid::Uuid;

use super::EstatePerformanceHealthDuty;
use super::nearest_rank::nearest_rank;

impl EstatePerformanceHealthDuty {
    /// Audit events read per page. A day of moderate activity (under 2 000
    /// audit writes) fits in one page; busier estates drain over several pages
    /// within one call. Same value as Swift `EstatePerformanceHealthDuty.pageSize`.
    pub const PAGE_SIZE: usize = 2_000;

    /// Maximum pages read per `run_health_duty` call. Same value as Swift
    /// `EstatePerformanceHealthDuty.maxPages`.
    pub const MAX_PAGES: usize = 10;

    /// Bind the duty to a GLK coordinator and its estate handle.
    /// The caller must release coordinator and maintenance guards before running it.
    /// The estate tag is the uppercase hyphenated UUID used by Swift.
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) -> Self {
        Self {
            coordinator,
            handle,
            estate_tag: Uuid::from_bytes(handle.estate_uuid).to_string().to_uppercase(),
        }
    }

    /// Emits `<base>_p50_ms` and `<base>_p95_ms` for an ascending-sorted sample
    /// vector. An empty vector emits 0 for both, so the stats store records
    /// "zero samples" rather than a missing row.
    pub(super) fn emit_percentiles(&self, base: &str, sorted: &[i64], ts: f64) {
        self.emit(&format!("{base}_p50_ms"), nearest_rank(sorted, 0.50) as f64, ts);
        self.emit(&format!("{base}_p95_ms"), nearest_rank(sorted, 0.95) as f64, ts);
    }

    /// Reports one metric tagged with this duty's estate.
    pub(super) fn emit(&self, name: &str, value: f64, ts: f64) {
        let mut tags = HashMap::new();
        tags.insert("estate".to_string(), self.estate_tag.clone());
        report!(StatSample::metric(name.to_string(), value, tags, ts));
    }
}

// `FactExtractionWorkStatus`: the estate's fact-extraction work counts and
// their drain-lane detail line.

#[derive(Debug)]
pub struct FactExtractionWorkStatus {
    pub selected_device_id: Option<String>,
    pub worker_reason: Option<String>,
    pub runnable: usize,
    pub waiting_resource: usize,
    pub deferred: usize,
    pub disabled: usize,
    pub in_flight: usize,
    pub partial: usize,
    pub retrying: usize,
    pub blocked: usize,
    pub rejected: usize,
    pub not_applicable: usize,
    pub completed_empty: usize,
    pub upgrades_owed:usize,
    /// Earliest `next_attempt_at` (epoch seconds) among sources scheduled for
    /// retry (not blocked-provider), so a settle loop can wait out the backoff.
    pub next_retry_at: Option<f64>,
    // False when no extractor is registered for the estate; the detail
    // prepends the explanation so an operator reading moot_drain_status with
    // pending rows sees "no extractor registered" ahead of the counts.
    pub extractor_registered: bool,
    /// The reason of the first source the provider blocked (a model that is
    /// not available now, such as one that failed to load on every unit), shown
    /// in the detail; none when nothing is blocked.
    pub blocked_reason: Option<String>,
}
impl Default for FactExtractionWorkStatus {
    fn default() -> Self {
        Self {
            selected_device_id: None, worker_reason: None,
            runnable: 0,
            waiting_resource: 0, deferred: 0, disabled: 0,
            in_flight: 0,
            partial: 0,
            retrying: 0,
            blocked: 0,
            rejected: 0,
            not_applicable: 0,
            completed_empty: 0,
            upgrades_owed:0,
            next_retry_at: None,
            extractor_registered: true,
            blocked_reason: None,
        }
    }
}
impl FactExtractionWorkStatus {
    /// The drain-lane detail, a fixed format compared byte for byte across ports:
    /// `upgrades owed: N; `, then the worker
    /// clause when present, then the per-state counts, all prefixed with
    /// `no extractor registered; ` when no extractor is registered, and
    /// `; blocked reason: R` after the counts when a source is blocked.
    pub fn detail(&self) -> String {
        let worker=self.selected_device_id.as_ref().map(|id|format!("worker sample: {id} ({}); ",self.worker_reason.as_deref().unwrap_or("unknown"))).unwrap_or_else(||self.worker_reason.as_ref().map(|reason|format!("worker: {reason}; ")).unwrap_or_default());
        let counts = format!(
            "upgrades owed: {}; {worker}ready: {}, deferred: {}, waiting resource: {}, disabled: {}, running: {}, partial: {}, retrying: {}, blocked: {}, rejected: {}, not applicable: {}, empty: {}",
            self.upgrades_owed, self.runnable, self.deferred, self.waiting_resource, self.disabled, self.in_flight, self.partial, self.retrying, self.blocked,
            self.rejected, self.not_applicable, self.completed_empty
        );
        let counts = match &self.blocked_reason { Some(reason) => format!("{counts}; blocked reason: {reason}"), None => counts };
        if !self.extractor_registered { return format!("no extractor registered; {counts}"); }
        counts
    }
}

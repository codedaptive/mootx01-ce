//! The publication guard's verdict and per-attempt trace, and the state-move attempt bound.

/// What a publication closure decided about the guarded source row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GuardVerdict {
    Passed,
    /// Access adjectives or provenance changed: refuse the source.
    SourceChanged,
    /// Only the state field moved, so the staged facts (normalized from this
    /// attempt's source read) would not match the rows the transaction stores:
    /// re-read, check the read against the inference snapshot and re-stage
    /// from it.
    StateMoved,
}

/// One publication attempt's trace: the closure's verdict and the result the
/// attempt staged (discarded unless it was accepted or a fact names it).
pub(super) struct GuardTrace {
    verdict: std::cell::Cell<GuardVerdict>,
    staged: std::cell::RefCell<Option<String>>,
}
impl GuardTrace {
    pub(super) fn new() -> Self { Self { verdict: std::cell::Cell::new(GuardVerdict::Passed), staged: std::cell::RefCell::new(None) } }
    pub(super) fn set(&self, verdict: GuardVerdict) { self.verdict.set(verdict); }
    pub(super) fn get(&self) -> GuardVerdict { self.verdict.get() }
    pub(super) fn record_staged(&self, result_id: &str) { *self.staged.borrow_mut() = Some(result_id.into()); }
    pub(super) fn staged(&self) -> Option<String> { self.staged.borrow().clone() }
}

/// Publication attempts while only the source's state field keeps moving under
/// the publication; past it the source is refused for this pass.
pub(super) const STATE_MOVE_ATTEMPTS: usize = 3;

use super::{Filter, HydrationLevel, Ordering};

/// Slots for the `recall` verb. Per spec § 7.8.3.
#[derive(Debug, Clone, PartialEq)]
pub struct RecallFrame {
    /// Filter chain interpreted as implicit conjunction (equivalent
    /// to `Filter::All(filter_chain)`). Per spec § 7.9.1.
    /// An empty chain is accepted: `BitmapEvaluator::insert_defaults`
    /// prepends the default state, trust, and sensitivity filters before
    /// evaluation, so an empty chain recalls currently-believed content.
    pub filter_chain: Vec<Filter>,
    /// How much of each row to hydrate. Per spec § 7.3.
    pub hydration_level: HydrationLevel,
    /// Maximum rows per page. `None` = implementation default.
    pub limit: Option<usize>,
    /// Ordering of results.
    pub ordering: Ordering,
    /// Historical reconstruction — return rows as they were at this
    /// HLC timestamp. `None` = current state. Per spec § 6.8.
    pub as_of: Option<substrate_types::hlc::HLC>,
    /// How many of the surfaced rows to write as recall-trace rows.
    /// `None` = write NO trace rows (the default). `Some(n)` = write at most
    /// the first `n` rows that were returned to the caller. Only the GLK
    /// RecallDirector primary locus call sets this; all other recall calls
    /// leave it `None` to avoid silent write amplification. Zero trace rows is
    /// correct for internal or VaultBridge-style scans that do not participate
    /// in the reward cycle.
    pub trace_limit: Option<usize>,
}

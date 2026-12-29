use super::{Filter, HydrationLevel, Ordering, RecallFrame};

impl RecallFrame {
    /// Construct a `RecallFrame` with the spec defaults: `Structured`
    /// hydration, no limit, `ByEventTimeDesc` ordering, no `as_of`,
    /// no trace writes (`trace_limit = None`).
    pub fn new(filter_chain: Vec<Filter>) -> Self {
        Self {
            filter_chain,
            hydration_level: HydrationLevel::Structured,
            limit: None,
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        }
    }
}

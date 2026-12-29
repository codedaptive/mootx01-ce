//! One composed recall as the recipe runs it.

use locus_kit::filter::Filter;

use super::ComposedRecallConfig;

/// One composed recall as the recipe runs it: the wire configuration, the
/// recall filter the caller built (lifecycle plus the `as_of` bound as
/// `Filter::EventBefore`, in epoch milliseconds like the stored drawer
/// `event_time`), and the `as_of` instant (epoch seconds) a
/// `TimeWindow` threshold measures from (`None` when the caller has none).
#[derive(Debug, Clone, PartialEq)]
pub struct ComposedRecallRequest {
    /// The wire configuration.
    pub config: ComposedRecallConfig,
    /// The filter every search source, the bound and the hydration apply.
    pub filter: Filter,
    /// The `as_of` instant, epoch seconds; required by a `TimeWindow`
    /// threshold.
    pub as_of: Option<i64>,
}

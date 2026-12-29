//! Closed HLC interval [start, end].

use crate::hlc::HLC;

/// Closed HLC interval [start, end].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeRange {
    /// Inclusive lower bound.
    pub start: HLC,
    /// Inclusive upper bound.
    pub end: HLC,
}

impl TimeRange {
    /// Build a range. Panics if `end` precedes `start`.
    pub fn new(start: HLC, end: HLC) -> Self {
        assert!(start <= end, "TimeRange end must not precede start");
        Self { start, end }
    }
    /// True when `start <= hlc <= end`; both bounds are inclusive.
    pub fn contains(&self, hlc: HLC) -> bool {
        self.start <= hlc && hlc <= self.end
    }
}

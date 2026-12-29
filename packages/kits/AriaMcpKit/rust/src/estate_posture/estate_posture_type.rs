//! `EstatePosture`: whether the served estate is live or frozen.

/// Whether the served estate is live (the default) or frozen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstatePosture {
    /// Normal serve: background workers run, recall traces and reward marks
    /// are written, mutating tools execute.
    Live,
    /// Snapshot serve: `mootx01 serve --frozen` or `MOOTX01_FROZEN=1`.
    Frozen,
}

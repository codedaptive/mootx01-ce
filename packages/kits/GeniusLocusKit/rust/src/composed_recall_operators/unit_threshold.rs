// UnitThreshold: a membership filter over scored units.

use serde::{Deserialize, Serialize};

use super::ScoreSignal;

/// A membership filter over scored units. Each op keeps a subset and never
/// reorders. Counts are `i64`; a negative count keeps nothing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UnitThreshold {
    /// Keep units whose `signal` score is at least `value`.
    Floor { signal: ScoreSignal, value: f64 },
    /// Keep the `n` units with the highest `signal` score (ties by first
    /// member id ascending, then position).
    TopN { signal: ScoreSignal, n: i64 },
    /// Keep units whose `signal` score is at least `fraction` × the best.
    TopBand { signal: ScoreSignal, fraction: f64 },
    /// Keep units whose last time is at most `seconds` before `as_of` and not
    /// after it. Refused without an `as_of`.
    TimeWindow { seconds: i64 },
    /// Keep the `k` units with the latest last time (ties by first member id
    /// ascending, then position).
    LastUnits { k: i64 },
}

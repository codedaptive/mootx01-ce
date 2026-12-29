// estate_performance_health_duty/nearest_rank.rs
//
// The `nearest_rank` function.

/// Nearest-rank percentile over an ascending-sorted slice: index
/// `ceil(fraction * n) - 1`, clamped into range. Returns 0 for an empty slice.
/// Nearest rank is deterministic and needs no interpolation scheme, matching
/// what the benchmark harness uses for the same data and Swift
/// `EstatePerformanceHealthDuty.percentile`.
pub(super) fn nearest_rank(sorted: &[i64], fraction: f64) -> i64 {
    if sorted.is_empty() {
        return 0;
    }
    let n = sorted.len();
    let rank = (fraction * n as f64).ceil() as i64 - 1;
    let idx = rank.clamp(0, n as i64 - 1) as usize;
    sorted[idx]
}

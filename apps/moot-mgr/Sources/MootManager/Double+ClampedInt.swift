// Double+ClampedInt.swift
// Trap-free Double -> Int narrowing for untrusted metric sample values.

extension Double {
    /// Rounds with `rule`, then saturates into `range`. Never traps.
    ///
    /// `Int(Double)` traps on NaN, on ±infinity and on any value outside Int's range, and metric
    /// sample values arrive from the wire, so every bound check happens in Double space before the
    /// one `Int(_:)` call. The upper check is `>=` because `Double(Int.max)` rounds up to 2^63,
    /// which is itself out of Int's range; with `>` a value of exactly 2^63 would reach `Int(_:)`.
    /// NaN maps to 0 (clamped into `range`), the same as the Rust port gives for these values:
    /// `value as i64` in rust/src/manager/moot_manager_server_payload/server_count.rs gives 0 for
    /// NaN, and rust/src/manager/moot_manager_graph_payload/fallback_communities.rs keeps NaN
    /// through `.clamp(0.0, 10_000.0)`, whose `as i64` then gives 0.
    func clampedInt(rounding rule: FloatingPointRoundingRule, in range: ClosedRange<Int>) -> Int {
        let r = rounded(rule)
        if r.isNaN { return Swift.min(Swift.max(0, range.lowerBound), range.upperBound) }
        if r >= Double(range.upperBound) { return range.upperBound }
        if r <= Double(range.lowerBound) { return range.lowerBound }
        return Int(r)
    }
}

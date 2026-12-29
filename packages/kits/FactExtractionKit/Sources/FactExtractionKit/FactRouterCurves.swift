import Foundation

/// One group's curves-mode parameters (the router config's `curves` object).
/// A group may carry none; the curves mode then refuses the config
/// (`FactRouterConfig.init(data:thresholdMode:)`). Rust: `FactRouterCurves`.
public struct FactRouterCurves: Sendable, Equatable {
    /// Variant → template → `L[byte]`, the curve's reliability q at that byte
    /// as `floor(-1024 * log2(1 - q) + 0.5)` (capped at 65535), non-decreasing
    /// in the byte.
    public let tables: [String: [String: [UInt16]]]
    /// A vote passes alone at `L >= k` (q >= the target), and the trusted
    /// variant agrees with an alternative at `L_t >= kFloor`, `L_a >= kFloor`
    /// and `L_t + L_a >= k`, which is `1 - (1 - q_t)(1 - q_a) >= target` with
    /// each q at least the floor.
    public let k: Int
    public let kFloor: Int

    /// The parameters as given; `FactRouterGroup.init` validates them against
    /// the group's variants and templates.
    public init(tables: [String: [String: [UInt16]]], k: Int, kFloor: Int) {
        self.tables = tables; self.k = k; self.kFloor = kFloor
    }
}

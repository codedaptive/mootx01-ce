/// Comparison operators used by `thresholdCompare`.
public enum ThresholdOp: Sendable {
    /// Field value is strictly less than `value`. Used for open-upper
    /// bounds, e.g. `trust < 4` for trustworthy.
    case lessThan
    /// Field value is less than or equal to `value`.
    case lessThanOrEqual
    /// Field value is greater than or equal to `value`. Used for
    /// open-lower bounds, e.g. `trust >= 4` for requires-confirmation.
    case greaterThanOrEqual
}

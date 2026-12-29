import Foundation

/// Where a hosted model's load landed: its unit, and why it is off the unit it
/// prefers (nil when on it).
public struct HostedPlacement: Sendable, Equatable {
    /// The unit the model loaded on.
    public let unit: ModelComputeUnit
    /// Why it is off the unit it prefers; nil on it.
    public let fallbackReason: String?

    /// A placement on `unit`, off its preferred unit for `fallbackReason`.
    public init(unit: ModelComputeUnit, fallbackReason: String? = nil) {
        self.unit = unit
        self.fallbackReason = fallbackReason
    }
}

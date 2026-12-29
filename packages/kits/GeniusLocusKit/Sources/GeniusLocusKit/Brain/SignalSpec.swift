import Foundation
import LocusKit

/// Caller-supplied signal description from architecture spec §7.8.5.
///
/// `emit` is the only execution-bearing field: when the trigger fires,
/// the scheduler invokes `emit(context)` and feeds the returned
/// emissions through the single serial lane. The closure is
/// `@Sendable` so the scheduler can hop actor isolations when needed.
public struct SignalSpec: Sendable {
    public let name: String
    public let trigger: SignalTrigger
    public let resourceCost: ResourceCostEstimate
    public let freshnessTarget: TimeInterval
    public let concurrencyPolicy: ConcurrencyPolicy
    public let emit: @Sendable (SignalContext) async -> [SignalEmission]

    public init(
        name: String,
        trigger: SignalTrigger,
        resourceCost: ResourceCostEstimate = .zero,
        freshnessTarget: TimeInterval = 60,
        concurrencyPolicy: ConcurrencyPolicy = .single,
        emit: @escaping @Sendable (SignalContext) async -> [SignalEmission]
    ) {
        self.name = name
        self.trigger = trigger
        self.resourceCost = resourceCost
        self.freshnessTarget = freshnessTarget
        self.concurrencyPolicy = concurrencyPolicy
        self.emit = emit
    }
}

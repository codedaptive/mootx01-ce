import Foundation
import LocusKit

/// Named predicate carried inside `SignalTrigger.condition`. The name
/// is surfaced in `SignalReport` so diagnostics can identify the
/// condition without exposing the closure.
public struct ConditionPredicate: Sendable {
    public let name: String
    public let evaluate: @Sendable (SignalContext) async -> Bool

    public init(
        name: String,
        evaluate: @escaping @Sendable (SignalContext) async -> Bool
    ) {
        self.name = name
        self.evaluate = evaluate
    }
}

import Foundation
import LocusKit

public struct SignalReadReceipt: Codable, Sendable, Equatable {
    public let requestedSignal: SignalSelector
    public let appliedSignal: SignalSelector?
    public let resolvedModelID: String?
    public let representation: String?
    public let generation: String?
    public let scopeGenerations: [String: String]?
    public let scope: SignalScope
    public let candidateOrigin: String
    public let coverage: SignalReadCoverage
    public let availability: String
    public let reason: String?
    public let fallback: String
    public let elapsedMilliseconds: Double
    /// Applied candidate-frontier cap; it is not a count of hidden source rows.
    public let actualBudget: Int

    public init(requestedSignal: SignalSelector, appliedSignal: SignalSelector? = nil,
                resolvedModelID: String? = nil, representation: String? = nil,
                generation: String? = nil, scopeGenerations: [String: String]? = nil, scope: SignalScope,
                candidateOrigin: String = "selected_signal",
                coverage: SignalReadCoverage = SignalReadCoverage(),
                availability: String, reason: String? = nil, fallback: String = "none",
                elapsedMilliseconds: Double = 0, actualBudget: Int = 0) {
        self.requestedSignal = requestedSignal
        self.appliedSignal = appliedSignal
        self.resolvedModelID = resolvedModelID
        self.representation = representation
        self.generation = generation
        self.scopeGenerations = scopeGenerations
        self.scope = scope
        self.candidateOrigin = candidateOrigin
        self.coverage = coverage
        self.availability = availability
        self.reason = reason
        self.fallback = fallback
        self.elapsedMilliseconds = elapsedMilliseconds
        self.actualBudget = actualBudget
    }
}

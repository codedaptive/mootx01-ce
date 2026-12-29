import Foundation

public struct FactGroundingReport: Sendable, Equatable {
    public let accepted: [GroundedFactCandidate]
    public let rejected: [FactGroundingRejection]

    public init(accepted: [GroundedFactCandidate], rejected: [FactGroundingRejection]) {
        self.accepted = accepted
        self.rejected = rejected
    }
}

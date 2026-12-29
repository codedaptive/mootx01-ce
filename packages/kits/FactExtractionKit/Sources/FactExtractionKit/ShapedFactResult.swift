import Foundation

public struct ShapedFactResult: Codable, Equatable, Sendable {
    public let response: FactExtractionResponse
    public let canonicalCandidates: [ShapedFactCandidate]
    public let coverage: FactShapeCoverage
    public let rejectedReasons: [String]
    public let outcome: ShapedFactOutcome
    public let stopReason: String?

    public init(response: FactExtractionResponse, canonicalCandidates: [ShapedFactCandidate],
                coverage: FactShapeCoverage, rejectedReasons: [String],
                outcome: ShapedFactOutcome, stopReason: String? = nil) {
        self.response = response
        self.canonicalCandidates = canonicalCandidates
        self.coverage = coverage
        self.rejectedReasons = rejectedReasons
        self.outcome = outcome
        self.stopReason = stopReason
    }
}

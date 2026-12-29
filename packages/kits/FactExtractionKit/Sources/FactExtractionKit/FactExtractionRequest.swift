import Foundation

/// Provider input. `sourceText` is an exact contiguous slice of the original
/// drawer body; the host validates model evidence against that same body.
public struct FactExtractionRequest: Sendable, Codable, Equatable {
    public let sourceID: String
    public let sourceDigest: String
    public let sourceText: String
    public let eligibleSourceSpans: [FactSourceSpan]
    public let maximumFacts: Int

    public init(
        sourceID: String,
        sourceDigest: String,
        sourceText: String,
        eligibleSourceSpans: [FactSourceSpan],
        maximumFacts: Int
    ) {
        self.sourceID = sourceID
        self.sourceDigest = sourceDigest
        self.sourceText = sourceText
        self.eligibleSourceSpans = eligibleSourceSpans
        self.maximumFacts = maximumFacts
    }

    private enum CodingKeys: String, CodingKey {
        case sourceID = "sourceId"
        case sourceDigest
        case sourceText
        case eligibleSourceSpans
        case maximumFacts
    }
}

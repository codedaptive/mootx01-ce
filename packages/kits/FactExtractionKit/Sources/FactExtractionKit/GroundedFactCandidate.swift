import Foundation

/// A candidate that has been resolved to exact original-source offsets.
public struct GroundedFactCandidate: Sendable, Codable, Equatable {
    public let sourceAttributionProof: SourceAttributionProof?
    public let subject: String
    public let predicate: String
    public let object: String
    public let evidenceQuote: String
    public let evidenceSpan: FactSourceSpan
    public let confidence: Double
    public let assertionKind: FactAssertionKind
    public let searchAliases: [String]
    public let searchProjection: String

    public init(
        subject: String,
        predicate: String,
        object: String,
        evidenceQuote: String,
        evidenceSpan: FactSourceSpan,
        confidence: Double,
        assertionKind: FactAssertionKind,
        searchAliases: [String],
        searchProjection: String,
        sourceAttributionProof: SourceAttributionProof? = nil
    ) {
        self.sourceAttributionProof = sourceAttributionProof
        self.subject = subject
        self.predicate = predicate
        self.object = object
        self.evidenceQuote = evidenceQuote
        self.evidenceSpan = evidenceSpan
        self.confidence = confidence
        self.assertionKind = assertionKind
        self.searchAliases = searchAliases
        self.searchProjection = searchProjection
    }
}

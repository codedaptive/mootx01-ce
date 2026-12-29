import Foundation

/// Untrusted structured output from a model. Evidence offsets are deliberately
/// absent: the host resolves the quote against the original source so a model
/// cannot claim a fabricated location.
public struct FactCandidate: Sendable, Codable, Equatable {
    public let sourceAttributionProof: SourceAttributionProof?
    public let subject: String
    public let predicate: String
    public let object: String
    public let evidenceQuote: String
    public let confidence: Double
    public let assertionKind: FactAssertionKind
    public let searchAliases: [String]

    public init(
        subject: String,
        predicate: String,
        object: String,
        evidenceQuote: String,
        confidence: Double,
        assertionKind: FactAssertionKind = .asserted,
        searchAliases: [String] = [],
        sourceAttributionProof: SourceAttributionProof? = nil
    ) {
        self.sourceAttributionProof = sourceAttributionProof
        self.subject = subject
        self.predicate = predicate
        self.object = object
        self.evidenceQuote = evidenceQuote
        self.confidence = confidence
        self.assertionKind = assertionKind
        self.searchAliases = searchAliases
    }
}

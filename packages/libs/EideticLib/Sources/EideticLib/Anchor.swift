/// The result of an EideticLib lookup. Pure data. Its Codable keys are
/// `code`, `wikidataQID`, `confidence` and `dataVersion`.
public struct Anchor: Equatable, Sendable, Codable {

    /// The FDC code matched for the term. Empty string for empty or
    /// whitespace-only input; `000` when non-empty input has no specific
    /// match. Never a guess.
    public let code: String

    /// The dominant concept's Wikidata Q-ID. For `.text` content, the
    /// highest-count Q-ID in the concept bag that supports the chosen
    /// code; when the code is `005` and a programming language is
    /// detected, the detected language's Q-ID replaces it. For non-empty
    /// `.code` content the code is always `005` and the Q-ID comes only
    /// from language detection. `nil` when none of these yields a Q-ID,
    /// including empty or whitespace-only input.
    public let wikidataQID: String?

    /// Confidence packed into the substrate provenance
    /// confidence field's value set: 0=null, 16=low, 32=medium,
    /// 48=high, 56=verified.
    public let confidence: UInt8

    /// The FDC signatures version that produced this answer. Lets
    /// callers record provenance per substrate invariant I-4.
    public let dataVersion: String

    /// Creates an anchor from its four fields. No validation is applied.
    public init(
        code: String,
        wikidataQID: String?,
        confidence: UInt8,
        dataVersion: String
    ) {
        self.code = code
        self.wikidataQID = wikidataQID
        self.confidence = confidence
        self.dataVersion = dataVersion
    }

}

import Foundation

// FactIR, one subject / predicate / object assertion riding a note.
// MARK: - FactIR

/// One subject / predicate / object assertion riding a note.
///
/// `FactIR` is the IR-level representation of a knowledge-graph fact: a KG fact
/// in the substrate, or a graph relation (entity → relationship → entity) in a
/// programmatic external memory tool. Under data-movement privacy tiers, the
/// full-fidelity IR carries facts as first-class data, so an exporter's graph
/// layer survives the interchange boundary. Mapping facts to substrate nouns is
/// adapter and bridge territory; the IR only guarantees no fact is lost in transit.
public struct FactIR: Codable, Sendable, Equatable {

    /// The assertion's subject — an entity name or identifier, verbatim
    /// from the producing tool.
    public var subject: String

    /// The relationship between subject and object.
    public var predicate: String

    /// The assertion's object — an entity name, identifier, or literal.
    public var object: String

    /// Start of the assertion's validity window, when known, as an
    /// ISO8601 string in LocusKit's canonical format (consistent with
    /// `OccurredAt.iso8601`). nil means "valid since unknown/always".
    public var validFrom: String?

    /// End of the assertion's validity window, when known, as an ISO8601
    /// string. nil means "still valid / no recorded end".
    public var validTo: String?

    /// Producer-reported confidence in [0, 1], when the source tool
    /// scores its assertions. nil means unscored.
    public var confidence: Double?

    public init(
        subject: String,
        predicate: String,
        object: String,
        validFrom: String? = nil,
        validTo: String? = nil,
        confidence: Double? = nil
    ) {
        self.subject = subject
        self.predicate = predicate
        self.object = object
        self.validFrom = validFrom
        self.validTo = validTo
        self.confidence = confidence
    }
}

import Foundation

/// Source-exact selected-template fields, stored in the canonical JSON column.
public struct KGFactTemplatePayload: Codable, Equatable, Sendable {
    public let template: String
    public let variant: String?
    public let parent: String
    public let fields: [String: String]
    public let conversationDate: String?
    public let speaker: String?
    public let sourceRowID: String
    public let libraryDigest: String
    /// The producing template's library bit (ADR-037), kept so the stored
    /// value round-trips the extraction payload exactly; nil for values
    /// written before template bits existed. Omitted from JSON when nil.
    public let bit: Int?
    /// The fact's confidence as extracted (contract 2.0.0 C17): the judge's
    /// confidence, else the parser's fixed 0.5. Nil for values written
    /// before confidences were stored; omitted from JSON when nil.
    public let confidence: Double?
    /// The finder list entry's confidence (contract 2.0.0 C16). JSON key
    /// `finder_confidence`; omitted when nil.
    public let finderConfidence: Double?

    private enum CodingKeys: String, CodingKey {
        case template, variant, parent, fields, conversationDate, speaker, sourceRowID, libraryDigest, bit, confidence
        case finderConfidence = "finder_confidence"
    }

    /// A stored template payload; the two confidences default to absent.
    public init(template: String, variant: String?, parent: String, fields: [String: String],
                conversationDate: String?, speaker: String?, sourceRowID: String, libraryDigest: String,
                bit: Int?, confidence: Double? = nil, finderConfidence: Double? = nil) {
        self.template = template; self.variant = variant; self.parent = parent; self.fields = fields
        self.conversationDate = conversationDate; self.speaker = speaker; self.sourceRowID = sourceRowID
        self.libraryDigest = libraryDigest; self.bit = bit
        self.confidence = confidence; self.finderConfidence = finderConfidence
    }
}

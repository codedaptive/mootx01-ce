import Foundation

/// All values are retained; the triple is only a searchable projection.
///
/// GeniusLocusKit's derivation receiver decodes this type from another
/// device's bytes, where `fields` is a dictionary position: a field added here
/// is classified in its received JSON positions (dictionary, identifier,
/// integer, text or number: Swift `ReceivedJSON`, Rust `received_json`).
public struct FactTemplatePayload: Codable, Equatable, Sendable {
    public let template: String
    public let variant: String?
    public let parent: String
    public let fields: [String: String]
    public let conversationDate: String?
    public let speaker: String?
    public let sourceRowID: String
    public let libraryDigest: String
    /// The producing template's permanent bit, copied from its library
    /// definition. Optional because checkpoints and accepted artifacts written
    /// before template bits existed carry none; nil records no template. The
    /// wire form omits the key when nil.
    public let bit: Int?
    /// The fact's confidence (contract 2.0.0 C17): the judge's confidence
    /// when a judge package is configured, else the parser's fixed 0.5. The
    /// same value as the candidate's `FactCandidate.confidence`, kept here so
    /// the stored fact carries it exactly (the operational bitmap holds only
    /// its band). Nil for payloads written before confidences were stored;
    /// the wire form omits the key when nil.
    public let confidence: Double?
    /// The confidence of the selector entry that routed the span to this
    /// template (contract C16 v3), stored beside `confidence`. Wire key
    /// `finder_confidence`; omitted when nil.
    public let finderConfidence: Double?
    private enum CodingKeys: String, CodingKey {
        case template, variant, parent, fields, conversationDate, speaker, sourceRowID, libraryDigest, bit, confidence
        case finderConfidence = "finder_confidence"
    }
    public init(template:String, variant:String?, parent:String, fields:[String:String], conversationDate:String?, speaker:String?, sourceRowID:String, libraryDigest:String, bit:Int? = nil, confidence:Double? = nil, finderConfidence:Double? = nil) {
        self.libraryDigest=libraryDigest; self.bit=bit; self.confidence=confidence; self.finderConfidence=finderConfidence
        self.template=template; self.variant=variant; self.parent=parent; self.fields=fields; self.conversationDate=conversationDate; self.speaker=speaker; self.sourceRowID=sourceRowID
    }
    /// The same payload carrying `confidence` and `finderConfidence`.
    public func scored(confidence:Double, finderConfidence:Double) -> FactTemplatePayload {
        FactTemplatePayload(template:template, variant:variant, parent:parent, fields:fields, conversationDate:conversationDate, speaker:speaker, sourceRowID:sourceRowID, libraryDigest:libraryDigest, bit:bit, confidence:confidence, finderConfidence:finderConfidence)
    }
}

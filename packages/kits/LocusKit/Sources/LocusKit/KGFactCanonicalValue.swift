import Foundation

/// Typed canonical data is kept separate from the subject, predicate and
/// object triple and from the operational assertion-quality bitmap.
public struct KGFactCanonicalValue: Codable, Equatable, Sendable {
    public let sourceAttributionProof: KGSourceAttributionProof?
    public let templatePayload: KGFactTemplatePayload?
    public let catalogID: String
    public let catalogDigest: String
    public let shapeID: String
    public let predicateID: String
    public let valueType: KGFactCanonicalValueType
    public let normalizedValue: String
    public let temporalPrecision: KGFactTemporalPrecision?
    public let assertionKind: KGAssertionKind
    public let polarity: KGFactPolarity
    public let modality: KGFactModality
    public let attribution: String?
    public let payloadVersion: Int

    public init(catalogID: String, catalogDigest: String, shapeID: String, predicateID: String,
                valueType: KGFactCanonicalValueType, normalizedValue: String,
                temporalPrecision: KGFactTemporalPrecision?, assertionKind: KGAssertionKind,
                polarity: KGFactPolarity, modality: KGFactModality, attribution: String?,
                payloadVersion: Int, sourceAttributionProof: KGSourceAttributionProof? = nil, templatePayload: KGFactTemplatePayload? = nil) {
        self.templatePayload = templatePayload
        self.sourceAttributionProof = sourceAttributionProof
        self.catalogID = catalogID
        self.catalogDigest = catalogDigest
        self.shapeID = shapeID
        self.predicateID = predicateID
        self.valueType = valueType
        self.normalizedValue = normalizedValue
        self.temporalPrecision = temporalPrecision
        self.assertionKind = assertionKind
        self.polarity = polarity
        self.modality = modality
        self.attribution = attribution
        self.payloadVersion = payloadVersion
    }
}

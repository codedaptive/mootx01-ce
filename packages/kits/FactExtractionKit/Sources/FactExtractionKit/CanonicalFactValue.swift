import Foundation

/// Typed value written beside a KGFact. Its payload keeps the source's
/// polarity, modality and attribution without changing the triple.
/// GeniusLocusKit's derivation receiver decodes this type from another
/// device's bytes, so every field added here or to a nested type must be
/// classified in its received JSON position: dictionary, identifier,
/// integer, text or number (Swift `ReceivedJSON`, Rust `received_json`).
public struct CanonicalFactValue: Codable, Equatable, Sendable {
    public let sourceAttributionProof: SourceAttributionProof?
    public let templatePayload: FactTemplatePayload?
    public let catalogID: String
    public let catalogDigest: String
    public let shapeID: String
    public let predicateID: String
    public let valueType: CanonicalFactValueType
    public let normalizedValue: String
    public let temporalPrecision: CanonicalTemporalPrecision?
    public let assertionKind: FactAssertionKind
    public let polarity: CanonicalFactPolarity
    public let modality: CanonicalFactModality
    public let attribution: String?
    public let payloadVersion: Int

    public init(catalogID: String = FactShapeCatalog.catalogID,
                catalogDigest: String = FactShapeCatalog.digest,
                shapeID: String, predicateID: String, valueType: CanonicalFactValueType,
                normalizedValue: String, temporalPrecision: CanonicalTemporalPrecision?,
                assertionKind: FactAssertionKind, polarity: CanonicalFactPolarity,
                modality: CanonicalFactModality, attribution: String?, payloadVersion: Int = 1,
                sourceAttributionProof: SourceAttributionProof? = nil, templatePayload: FactTemplatePayload? = nil) {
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

    private enum CodingKeys: String, CodingKey {
        case catalogID = "catalog_id"
        case catalogDigest = "catalog_digest"
        case shapeID = "shape_id"
        case predicateID = "predicate_id"
        case valueType = "value_type"
        case normalizedValue = "normalized_value"
        case temporalPrecision = "temporal_precision"
        case assertionKind = "assertion_kind"
        case polarity
        case modality
        case attribution
        case payloadVersion = "payload_version"
        case sourceAttributionProof
        case templatePayload = "template_payload"
    }

    public func canonicalPayload() throws -> String {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        return String(decoding: try encoder.encode(self), as: UTF8.self)
    }
}

import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

/// The snake_case encoding of `KGFactCanonicalValue` that stored rows may still
/// hold, read only through `FactCanonicalValueStore.earlierRustPayloadValue`.
/// Its enum fields decode into the shared vocabulary, so a value Swift could
/// not hold fails to decode. Unknown keys are ignored, as the shared decoder
/// ignores them.
struct EarlierRustCanonicalValue: Decodable {
    let templatePayload: KGFactTemplatePayload?
    let sourceAttributionProof: KGSourceAttributionProof?
    let catalogID: String
    let catalogDigest: String
    let shapeID: String
    let predicateID: String
    let valueType: KGFactCanonicalValueType
    let normalizedValue: String
    let temporalPrecision: KGFactTemporalPrecision?
    let assertionKind: String
    let polarity: KGFactPolarity
    let modality: KGFactModality
    let attribution: String?
    let payloadVersion: Int

    private enum CodingKeys: String, CodingKey {
        case templatePayload = "template_payload"
        case sourceAttributionProof
        case catalogID = "catalog_id"
        case catalogDigest = "catalog_digest"
        case shapeID = "shape_id"
        case predicateID = "predicate_id"
        case valueType = "value_type"
        case normalizedValue = "normalized_value"
        case temporalPrecision = "temporal_precision"
        case assertionKind = "assertion_kind"
        case polarity, modality, attribution
        case payloadVersion = "payload_version"
    }

    /// The same value in the shared format, or nil. The assertion kind names
    /// are the ones that encoding wrote (FactExtractionKit's
    /// `FactAssertionKind` names, plus `contradicted`); an identity
    /// `FactCanonicalValueStore.insert` would refuse is not converted.
    var sharedValue: KGFactCanonicalValue? {
        let kinds: [String: KGAssertionKind] = ["asserted": .asserted, "inferred": .inferred,
                                                "hypothesized": .hypothesized, "contradicted": .contradicted]
        guard let kind = kinds[assertionKind], payloadVersion > 0,
              !catalogID.isEmpty, !shapeID.isEmpty, !predicateID.isEmpty else { return nil }
        return KGFactCanonicalValue(catalogID: catalogID, catalogDigest: catalogDigest, shapeID: shapeID,
            predicateID: predicateID, valueType: valueType, normalizedValue: normalizedValue,
            temporalPrecision: temporalPrecision, assertionKind: kind, polarity: polarity, modality: modality,
            attribution: attribution, payloadVersion: payloadVersion,
            sourceAttributionProof: sourceAttributionProof, templatePayload: templatePayload)
    }
}

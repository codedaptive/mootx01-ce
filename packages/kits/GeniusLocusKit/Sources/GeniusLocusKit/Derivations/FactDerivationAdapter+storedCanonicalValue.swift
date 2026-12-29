import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// The stored LocusKit form of a typed candidate's canonical value, built
    /// field by field: the assertion kind is the published fact's, the
    /// vocabulary fields carry the same raw values, and the template payload
    /// and the source attribution proof keep their JSON form. Publication
    /// stores it and the receiver compares a stored row with it whole
    /// (`validateReceivedFactRows`).
    static func storedCanonicalValue(_ value: CanonicalFactValue, assertionKind: KGAssertionKind) throws -> KGFactCanonicalValue {
        guard let valueType = KGFactCanonicalValueType(rawValue: value.valueType.rawValue),
              let polarity = KGFactPolarity(rawValue: value.polarity.rawValue),
              let modality = KGFactModality(rawValue: value.modality.rawValue) else {
            throw DerivationStoreError.invalid("canonical publication vocabulary")
        }
        let proof = try value.sourceAttributionProof.map {
            try JSONDecoder().decode(KGSourceAttributionProof.self, from: JSONEncoder().encode($0))
        }
        return KGFactCanonicalValue(catalogID: value.catalogID, catalogDigest: value.catalogDigest,
            shapeID: value.shapeID, predicateID: value.predicateID, valueType: valueType,
            normalizedValue: value.normalizedValue,
            temporalPrecision: value.temporalPrecision.flatMap { KGFactTemporalPrecision(rawValue: $0.rawValue) },
            assertionKind: assertionKind, polarity: polarity, modality: modality,
            attribution: value.attribution, payloadVersion: value.payloadVersion, sourceAttributionProof: proof,
            templatePayload: try value.templatePayload.map { try JSONDecoder().decode(KGFactTemplatePayload.self, from: JSONEncoder().encode($0)) })
    }
}

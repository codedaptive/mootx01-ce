import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Codable compatibility

public extension KGFact {
    private enum CodingKeys: String, CodingKey {
        case id, subject, predicate, object, sourceDrawerID, addedBy
        case foreignSourceKey, foreignRecordID
        case evidenceQuote, evidenceStart, evidenceEnd
        case evidenceStartUTF8Byte, evidenceEndUTF8Byte, sourceDigest
        case extractorProviderID, extractorModelID, extractorModelVersion
        case extractionSchemaVersion, searchProjection, searchProjectionVersion
        case adjectiveBitmap, operationalBitmap, provenanceBitmap, templateBitmap, filedAt
    }

    init(from decoder: any Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        self.init(
            id: try values.decode(String.self, forKey: .id),
            subject: try values.decode(String.self, forKey: .subject),
            predicate: try values.decode(String.self, forKey: .predicate),
            object: try values.decode(String.self, forKey: .object),
            sourceDrawerID: try values.decode(String.self, forKey: .sourceDrawerID),
            addedBy: try values.decodeIfPresent(String.self, forKey: .addedBy) ?? "",
            foreignSourceKey: try values.decodeIfPresent(String.self, forKey: .foreignSourceKey) ?? "",
            foreignRecordID: try values.decodeIfPresent(String.self, forKey: .foreignRecordID) ?? "",
            evidenceQuote: try values.decodeIfPresent(String.self, forKey: .evidenceQuote) ?? "",
            evidenceStart: try values.decodeIfPresent(Int.self, forKey: .evidenceStart) ?? -1,
            evidenceEnd: try values.decodeIfPresent(Int.self, forKey: .evidenceEnd) ?? -1,
            evidenceStartUTF8Byte: try values.decodeIfPresent(Int.self, forKey: .evidenceStartUTF8Byte) ?? -1,
            evidenceEndUTF8Byte: try values.decodeIfPresent(Int.self, forKey: .evidenceEndUTF8Byte) ?? -1,
            sourceDigest: try values.decodeIfPresent(String.self, forKey: .sourceDigest) ?? "",
            extractorProviderID: try values.decodeIfPresent(String.self, forKey: .extractorProviderID) ?? "",
            extractorModelID: try values.decodeIfPresent(String.self, forKey: .extractorModelID) ?? "",
            extractorModelVersion: try values.decodeIfPresent(String.self, forKey: .extractorModelVersion) ?? "",
            extractionSchemaVersion: try values.decodeIfPresent(String.self, forKey: .extractionSchemaVersion) ?? "",
            searchProjection: try values.decodeIfPresent(String.self, forKey: .searchProjection) ?? "",
            searchProjectionVersion: try values.decodeIfPresent(String.self, forKey: .searchProjectionVersion) ?? "",
            adjectiveBitmap: try values.decodeIfPresent(Int64.self, forKey: .adjectiveBitmap) ?? 0,
            operationalBitmap: try values.decodeIfPresent(Int64.self, forKey: .operationalBitmap) ?? 0,
            provenanceBitmap: try values.decodeIfPresent(Int64.self, forKey: .provenanceBitmap) ?? 0,
            templateBitmap: try values.decodeIfPresent(Int64.self, forKey: .templateBitmap) ?? 0,
            filedAt: try values.decode(Date.self, forKey: .filedAt))
    }

    func encode(to encoder: any Encoder) throws {
        var values = encoder.container(keyedBy: CodingKeys.self)
        try values.encode(id, forKey: .id)
        try values.encode(subject, forKey: .subject)
        try values.encode(predicate, forKey: .predicate)
        try values.encode(object, forKey: .object)
        try values.encode(sourceDrawerID, forKey: .sourceDrawerID)
        try values.encode(addedBy, forKey: .addedBy)
        try values.encode(foreignSourceKey, forKey: .foreignSourceKey)
        try values.encode(foreignRecordID, forKey: .foreignRecordID)
        try values.encode(evidenceQuote, forKey: .evidenceQuote)
        try values.encode(evidenceStart, forKey: .evidenceStart)
        try values.encode(evidenceEnd, forKey: .evidenceEnd)
        try values.encode(evidenceStartUTF8Byte, forKey: .evidenceStartUTF8Byte)
        try values.encode(evidenceEndUTF8Byte, forKey: .evidenceEndUTF8Byte)
        try values.encode(sourceDigest, forKey: .sourceDigest)
        try values.encode(extractorProviderID, forKey: .extractorProviderID)
        try values.encode(extractorModelID, forKey: .extractorModelID)
        try values.encode(extractorModelVersion, forKey: .extractorModelVersion)
        try values.encode(extractionSchemaVersion, forKey: .extractionSchemaVersion)
        try values.encode(searchProjection, forKey: .searchProjection)
        try values.encode(searchProjectionVersion, forKey: .searchProjectionVersion)
        try values.encode(adjectiveBitmap, forKey: .adjectiveBitmap)
        try values.encode(operationalBitmap, forKey: .operationalBitmap)
        try values.encode(provenanceBitmap, forKey: .provenanceBitmap)
        // Written only when a template is recorded, so a fact without one
        // keeps its existing encoding: derivation artifacts hash this form,
        // and the Rust artifact writer omits the key the same way.
        if templateBitmap != 0 { try values.encode(templateBitmap, forKey: .templateBitmap) }
        try values.encode(filedAt, forKey: .filedAt)
    }
}

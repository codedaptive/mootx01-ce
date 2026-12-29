import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Optional machine-extraction fields threaded through the composed KGFact
/// capture door. Manual and imported callers use `.empty`.
public struct KGFactExtractionMetadata: Sendable, Equatable, Hashable, Codable {
    public let evidenceQuote: String
    public let evidenceStart: Int
    public let evidenceEnd: Int
    public let evidenceStartUTF8Byte: Int
    public let evidenceEndUTF8Byte: Int
    public let sourceDigest: String
    public let extractorProviderID: String
    public let extractorModelID: String
    public let extractorModelVersion: String
    public let extractionSchemaVersion: String
    public let searchProjection: String
    public let searchProjectionVersion: String
    public let operationalBitmap: Int64
    /// Templates that produced the fact (ADR-037); see `KGFact.templateBitmap`.
    public let templateBitmap: Int64

    public init(
        evidenceQuote: String, evidenceStart: Int, evidenceEnd: Int,
        evidenceStartUTF8Byte: Int, evidenceEndUTF8Byte: Int,
        sourceDigest: String, extractorProviderID: String, extractorModelID: String,
        extractorModelVersion: String, extractionSchemaVersion: String,
        searchProjection: String, searchProjectionVersion: String,
        operationalBitmap: Int64, templateBitmap: Int64 = 0
    ) {
        self.evidenceQuote = evidenceQuote
        self.evidenceStart = evidenceStart
        self.evidenceEnd = evidenceEnd
        self.evidenceStartUTF8Byte = evidenceStartUTF8Byte
        self.evidenceEndUTF8Byte = evidenceEndUTF8Byte
        self.sourceDigest = sourceDigest
        self.extractorProviderID = extractorProviderID
        self.extractorModelID = extractorModelID
        self.extractorModelVersion = extractorModelVersion
        self.extractionSchemaVersion = extractionSchemaVersion
        self.searchProjection = searchProjection
        self.searchProjectionVersion = searchProjectionVersion
        self.operationalBitmap = operationalBitmap
        self.templateBitmap = templateBitmap
    }

    public static let empty = KGFactExtractionMetadata(
        evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1,
        evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1, sourceDigest: "",
        extractorProviderID: "", extractorModelID: "", extractorModelVersion: "",
        extractionSchemaVersion: "", searchProjection: "", searchProjectionVersion: "",
        operationalBitmap: 0, templateBitmap: 0)
}

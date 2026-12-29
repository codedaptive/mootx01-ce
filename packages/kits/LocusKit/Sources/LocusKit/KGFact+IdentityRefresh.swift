import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

extension KGFact {
    /// This candidate under a stored fact's identity (LOCUSKIT_SPEC
    /// § FACT_EXTRACTION, Identity refresh): the stored id and the stored
    /// history fields (`addedBy`, the two foreign keys, `filedAt`), every
    /// other field the candidate's. The staged artifact then agrees with the row
    /// a refresh leaves on the claim, the history fields and every refreshed
    /// column; the row keeps its own review state, access bits, provenance and
    /// bit 13 (a receiver masks bits 14 and 15).
    func withInheritedIdentity(from stored: KGFact) -> KGFact {
        KGFact(id: stored.id, subject: subject, predicate: predicate, object: object,
            sourceDrawerID: sourceDrawerID, addedBy: stored.addedBy, foreignSourceKey: stored.foreignSourceKey,
            foreignRecordID: stored.foreignRecordID, evidenceQuote: evidenceQuote, evidenceStart: evidenceStart,
            evidenceEnd: evidenceEnd, evidenceStartUTF8Byte: evidenceStartUTF8Byte,
            evidenceEndUTF8Byte: evidenceEndUTF8Byte, sourceDigest: sourceDigest,
            extractorProviderID: extractorProviderID, extractorModelID: extractorModelID,
            extractorModelVersion: extractorModelVersion, extractionSchemaVersion: extractionSchemaVersion,
            searchProjection: searchProjection, searchProjectionVersion: searchProjectionVersion,
            adjectiveBitmap: adjectiveBitmap, operationalBitmap: operationalBitmap, provenanceBitmap: provenanceBitmap,
            templateBitmap: templateBitmap, filedAt: stored.filedAt)
    }

    /// This candidate carrying only a stored fact's id: the form staged for a
    /// match against a withdrawn row, which publication leaves untouched.
    func withID(_ id: String) -> KGFact {
        KGFact(id: id, subject: subject, predicate: predicate, object: object,
            sourceDrawerID: sourceDrawerID, addedBy: addedBy, foreignSourceKey: foreignSourceKey,
            foreignRecordID: foreignRecordID, evidenceQuote: evidenceQuote, evidenceStart: evidenceStart,
            evidenceEnd: evidenceEnd, evidenceStartUTF8Byte: evidenceStartUTF8Byte,
            evidenceEndUTF8Byte: evidenceEndUTF8Byte, sourceDigest: sourceDigest,
            extractorProviderID: extractorProviderID, extractorModelID: extractorModelID,
            extractorModelVersion: extractorModelVersion, extractionSchemaVersion: extractionSchemaVersion,
            searchProjection: searchProjection, searchProjectionVersion: searchProjectionVersion,
            adjectiveBitmap: adjectiveBitmap, operationalBitmap: operationalBitmap, provenanceBitmap: provenanceBitmap,
            templateBitmap: templateBitmap, filedAt: filedAt)
    }
}

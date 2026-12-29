import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Source access normalization

public extension KGFact {

    /// The source owns access policy and provenance at publication: this
    /// fact with the source's adjective bitmap and provenance bitmap. A
    /// superseded source remains evidence, so its state field (bits 0-5)
    /// becomes `.active` on the fact; the claim's lifecycle is its own.
    /// Use this same representation before staging a derivation artifact and
    /// when saving its facts, so the artifact and the stored rows agree (the
    /// derivation receiver compares them).
    func normalizedForSource(adjectiveBitmap source: Int64, provenance: Int64) -> KGFact {
        let adjective = Self.normalizedAdjectiveBitmap(forSource: source)
        return KGFact(id: id, subject: subject, predicate: predicate, object: object,
            sourceDrawerID: sourceDrawerID, addedBy: addedBy, foreignSourceKey: foreignSourceKey,
            foreignRecordID: foreignRecordID, evidenceQuote: evidenceQuote, evidenceStart: evidenceStart,
            evidenceEnd: evidenceEnd, evidenceStartUTF8Byte: evidenceStartUTF8Byte,
            evidenceEndUTF8Byte: evidenceEndUTF8Byte, sourceDigest: sourceDigest,
            extractorProviderID: extractorProviderID, extractorModelID: extractorModelID,
            extractorModelVersion: extractorModelVersion, extractionSchemaVersion: extractionSchemaVersion,
            searchProjection: searchProjection, searchProjectionVersion: searchProjectionVersion,
            adjectiveBitmap: adjective, operationalBitmap: operationalBitmap, provenanceBitmap: provenance,
            templateBitmap: templateBitmap, filedAt: filedAt)
    }

    /// Whether a stored fact's adjective bitmap agrees with the bitmap a
    /// derivation artifact carries for it, for the derivation receiver's row
    /// check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE). Outside the access fields
    /// (bits 6-23) and the state field (bits 0-5) the two must be equal. The
    /// state fields agree when equal, or when the stored one is contested and
    /// the artifact's accepted: a tightening of the source contested this
    /// device's copy (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
    /// Derivation receiver). The access fields agree when either:
    /// - all three equal the held source's (`sourceAdjective`): a source
    ///   re-grade copied them; or
    /// - each is at least as strict as the artifact's: the sensitivity ranks at
    ///   or above it, the exportability is private or the artifact's is public,
    ///   and the trust equals the artifact's, the held source's or the stored
    ///   row's recorded filed-access floor's (`floor`, `KGFact.accessFloor`)
    ///   when that floor holds a trust: a floor trust at its laxest (raw 0)
    ///   is no floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
    ///   Derivation receiver) and excuses nothing.
    ///   The arrival rule, the merge a drawer arriving after its facts applies
    ///   and a re-grade that keeps the stricter of the floor and the source
    ///   produce this, and a later exportability-only change on the source
    ///   never makes such a row wait for good.
    /// A mix that is laxer than the artifact (a public
    /// exportability under a private artifact, a lower sensitivity) never
    /// agrees, whatever the held source carries. Ranks are decoded
    /// (`FactSourceRegrade.sensitivityRank`, `isPublic`), never raw integers, and
    /// a stored sensitivity outside the four tiers agrees only as the
    /// artifact's own raw (the product reads such a raw as normal).
    static func storedAccessAgrees(stored: Int64, artifact: Int64, sourceAdjective: Int64?,
                                   floor: Int64? = nil) -> Bool {
        let access = FactSourceRegrade.accessMask
        let state = FactSourceRegrade.stateField
        guard stored & ~(access | state) == artifact & ~(access | state) else { return false }
        // The state field agrees when equal, or when a tightening of the
        // source contested this device's copy of a fact the artifact carries
        // accepted (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, Derivation
        // receiver); the access rule below still applies.
        guard stored & state == artifact & state
            || (FactSourceRegrade.isAccepted(artifact) && stored & state == Int64(RowState.contested.rawValue))
        else { return false }
        if let sourceAdjective, stored & access == sourceAdjective & access { return true }
        let trust = BitField.extractField(stored, shift: 18, width: 6)
        let trustAgrees = trust == BitField.extractField(artifact, shift: 18, width: 6)
            || sourceAdjective.map { trust == BitField.extractField($0, shift: 18, width: 6) } == true
            || floor.map { floor in
                // A floor field at its laxest value (trust raw 0) is unfloored.
                let floorTrust = BitField.extractField(floor, shift: 18, width: 6)
                return floorTrust != 0 && trust == floorTrust
            } == true
        // A stored sensitivity outside the four tiers names no tier (the typed
        // reader reads it as secret), so it agrees only when it is the
        // artifact's own raw.
        let storedSensitivity = BitField.extractField(stored, shift: 6, width: 6)
        let canonical = [0, 16, 32, 48].contains(storedSensitivity)
            || storedSensitivity == BitField.extractField(artifact, shift: 6, width: 6)
        return canonical && FactSourceRegrade.sensitivityRank(stored) >= FactSourceRegrade.sensitivityRank(artifact)
            && (!FactSourceRegrade.isPublic(stored) || FactSourceRegrade.isPublic(artifact))
            && trustAgrees
    }

    /// The adjective bitmap a fact takes from a source carrying `source`: the
    /// same bits, except that a superseded source's state field (bits 0-5)
    /// becomes `.active`. The one rule behind `normalizedForSource`; the fact
    /// publication guard compares two source bitmaps through it.
    static func normalizedAdjectiveBitmap(forSource source: Int64) -> Int64 {
        // State field mask, bits 0-5 (cookbook §2.3); `.active` is raw 0.
        let stateField: Int64 = 63
        return source & stateField == Int64(State.superseded.rawValue) ? source & ~stateField : source
    }
}

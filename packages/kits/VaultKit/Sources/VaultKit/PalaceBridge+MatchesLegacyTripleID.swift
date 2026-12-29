// PalaceBridge.matchesLegacyTripleID, the triple-id lookup of a no-key triple against the legacy snapshot.
extension PalaceBridge {

    /// True when the incoming triple has no palace key (`sourceKey` is empty) and
    /// its signature anchored on its own `tripleID` is in `legacyKGSignatures`,
    /// the pre-import snapshot built by `legacyKGSignatures(_:)`. A keyed triple
    /// never matches: the id lookup is for no-key triples only.
    static func matchesLegacyTripleID(
        subject: String,
        predicate: String,
        object: String,
        tripleID: String,
        sourceKey: String,
        legacyKGSignatures: Set<[UInt8]>
    ) -> Bool {
        sourceKey.isEmpty && legacyKGSignatures.contains(Array(kgTripleSignature(
            subject: subject, predicate: predicate, object: object, anchor: tripleID).utf8))
    }
}

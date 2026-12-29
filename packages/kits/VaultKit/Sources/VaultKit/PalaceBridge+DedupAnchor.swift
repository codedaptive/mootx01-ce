import LocusKit

// PalaceBridge.dedupAnchor(for:), the fourth slot of a stored fact's dedup signature.
extension PalaceBridge {

    /// The value that occupies the fourth slot of a stored fact's dedup signature.
    ///
    /// A fact this importer files carries the palace key in `foreignSourceKey`.
    /// A fact written by an earlier importer carries that same value in
    /// `sourceDrawerID`. Both placements must produce the identical string, or a
    /// re-import duplicates every row.
    ///
    /// A locally-filed fact has no foreign key, and its `sourceDrawerID` is a local
    /// drawer id (or empty), so local rows are unaffected.
    ///
    /// An empty-foreign-key row still anchors on its `sourceDrawerID`. The lookup of
    /// a no-key triple by its own id is separate (`matchesLegacyTripleID`).
    static func dedupAnchor(for fact: KGFact) -> String {
        fact.foreignSourceKey.isEmpty ? fact.sourceDrawerID : fact.foreignSourceKey
    }
}

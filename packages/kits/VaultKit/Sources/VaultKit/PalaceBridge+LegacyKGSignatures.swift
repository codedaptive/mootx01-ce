import LocusKit

// PalaceBridge.legacyKGSignatures, the snapshot of stored facts a no-key triple may match by its id.
extension PalaceBridge {

    /// The UTF-8 bytes of `kgTripleSignature` over subject, predicate, object and
    /// `sourceDrawerID`, for each stored fact whose `foreignSourceKey` is empty.
    ///
    /// Old Rust imports filed a no-key triple's own id in `sourceDrawerID` and set
    /// no foreign key, so only those rows can hold a triple id there. A row with a
    /// foreign key is signed on that key in the running set and is left out here,
    /// so a key that equals a triple id never suppresses a distinct triple.
    static func legacyKGSignatures(_ facts: [KGFact]) -> Set<[UInt8]> {
        Set(facts.filter { $0.foreignSourceKey.isEmpty }.map {
            Array(kgTripleSignature(
                subject: $0.subject, predicate: $0.predicate, object: $0.object,
                anchor: $0.sourceDrawerID
            ).utf8)
        })
    }
}

// PalaceBridge.kgTripleSignature, the re-import dedup key of one KG triple.
extension PalaceBridge {

    /// The dedup key of a KG triple: `signatureKey` over subject, predicate,
    /// object and the palace anchor, in that order. Built both for the
    /// estate's KG facts in `importPalaceWindow` and for each incoming triple in
    /// `importKGTriple`, so the two sides always compare like with like.
    static func kgTripleSignature(subject: String, predicate: String, object: String, anchor: String) -> String {
        signatureKey([subject, predicate, object, anchor])
    }
}

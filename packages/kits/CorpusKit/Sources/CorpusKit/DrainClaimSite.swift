/// Names the gated drain loop whose claim window a
/// `DrainClaimGate.claimWindowForTests` firing belongs to.
enum DrainClaimSite: Sendable, Equatable {
    /// The content engine's drain loop (`CorpusContentEngine.contentDrainPass`).
    case contentDrain
    /// The corpus encode drain loop (`Corpus.ingestDrainPass`).
    case corpusEncode
    /// The corpus bulk-import drain loop (`Corpus.importDrainPass`).
    case corpusImport
    /// The BM25 rebuild duty's loop (`BM25RebuildDuty.runPass`).
    case bm25Rebuild
}

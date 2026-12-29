/// Names the gated drain loop whose claim window a claim window hook firing
/// belongs to (see `drain_claim_gate::open_claim_window`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrainClaimSite {
    /// The content engine's drain loop.
    ContentDrain,
    /// The corpus encode drain loop.
    CorpusEncode,
    /// The corpus bulk-import drain loop.
    CorpusImport,
    /// The BM25 rebuild duty's loop.
    Bm25Rebuild,
}

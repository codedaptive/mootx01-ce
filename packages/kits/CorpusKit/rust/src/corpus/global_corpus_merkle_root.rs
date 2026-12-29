// global_corpus_merkle_root.rs: `Corpus::global_corpus_merkle_root`, the whole corpus's Merkle root.

use super::*;

impl Corpus {
    /// Estate-level corpus Merkle root — interior hash over all per-corpus roots.
    /// Returns `MerkleRoot::empty()` when no corpora exist.
    pub fn global_corpus_merkle_root(&self) -> CorpusKitResult<MerkleRoot> {
        self.bundle_store.global_corpus_merkle_root()
    }
}

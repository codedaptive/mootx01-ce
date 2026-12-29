// corpus_merkle_root.rs: `Corpus::corpus_merkle_root`, one source's Merkle root.

use super::*;

impl Corpus {
    /// Per-corpus Merkle root for a given source.
    /// Returns `MerkleRoot::empty()` when no metadata row exists.
    pub fn corpus_merkle_root(&self, source_id: &str) -> CorpusKitResult<MerkleRoot> {
        self.bundle_store.corpus_merkle_root(source_id)
    }
}

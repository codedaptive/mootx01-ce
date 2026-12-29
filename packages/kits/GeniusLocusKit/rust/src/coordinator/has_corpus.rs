//! `EstateCoordinator::has_corpus`: Returns `true` if a `Corpus` is registered for `handle`.

use super::*;

impl EstateCoordinator {
    /// Returns `true` if a `Corpus` is registered for `handle`.
    ///
    /// Used by tests and the admin plane to verify that `provision` (or
    /// `register_corpus`) wired the BM25 lane for the addressed estate.
    pub fn has_corpus(&self, handle: &EstateHandle) -> bool {
        self.corpus_kits.contains_key(handle)
    }
}

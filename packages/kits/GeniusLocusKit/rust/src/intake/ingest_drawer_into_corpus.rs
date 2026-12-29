// intake/ingest_drawer_into_corpus.rs — the inline ingest of one drawer into the
// estate's corpus.
use locus_kit::drawer::Drawer;

use super::verb_fail::verb_fail;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    // MARK: - Internals

    /// Ingest a single drawer into the estate's Corpus (the inline path).
    ///
    /// `source_id = drawer.id` (G4); `now = drawer.filed_at` for deterministic
    /// vector filing timestamps. A no-op when no Corpus is registered or the
    /// drawer content is empty.
    pub(super) fn ingest_drawer_into_corpus(
        &self,
        handle: &EstateHandle,
        drawer: &Drawer,
    ) -> Result<(), VerbDispatchError> {
        let corpus = match self.corpus_for(handle) {
            Some(c) => c,
            None => return Ok(()),
        };
        if drawer.content.is_empty() {
            return Ok(());
        }
        // The drawer row is already durably stored; the
        // engine resolves it through the LocusKit-backed adapter and indexes
        // it under its own Drawer ID (identity is direct — no chunk lane).
        corpus
            .index_content(&drawer.id, drawer.filed_at)
            .map_err(|e| verb_fail("capture", format!("corpus index_content failed: {e}")))?;
        Ok(())
    }
}

// Test support: the corpus engine a GLK estate runs on. `attached_corpus`
// builds an attached + whole-content engine over the estate's own storage and
// its LocusKit drawers, as `wire_substores` does for a GLK estate; most attached
// fixtures build their corpus with it. Two build theirs inline:
// capture_batch_parity (a separate corpus backing) and dreaming_queue_parity's
// frozen read-only reopen. `register_attached` registers a fixture's corpus.
// Content enters through `index_content` of captured drawers: an attached
// engine refuses `ingest`.

use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

/// An attached whole-content engine over `handle`'s storage and drawers.
pub fn attached_corpus(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    models: Vec<EmbeddingModelConfig>,
) -> Arc<CorpusContentEngine> {
    let storage = coord.inventory_snapshot_storage(handle).expect("estate storage");
    genius_locus_kit::test_support::attached_corpus(coord, handle, storage, models)
}

/// Registers `corpus` as `handle`'s recall corpus.
pub fn register_attached(
    coord: &mut EstateCoordinator,
    handle: &EstateHandle,
    corpus: Arc<CorpusContentEngine>,
) {
    coord.register_corpus(handle, corpus).expect("register_corpus");
}

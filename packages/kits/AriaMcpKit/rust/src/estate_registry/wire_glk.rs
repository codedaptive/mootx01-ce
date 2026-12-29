//! `wire_glk`: the one sub-store wire call every backend shares.

use std::sync::Arc;

// The default recall ensemble (RandomIndexing only; wing LSA is GeniusLocusKit's).
// Lives in the providers crate because it NEWs the concrete providers; this
// crate is downstream of it.
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use persistence_kit::storage::Storage;

use super::lock_coordinator;

/// The one wire call every backend shares: `EstateCoordinator::wire_glk_substores`
/// with the canonical `default_ensemble()` (RandomIndexing only). It opens the attached-mode
/// CorpusContentEngine on `storage`, reconciles the configured providers,
/// registers the Corpus and its shared VectorStore, opens the GLK composite
/// schema, installs the on_encoded encode rider, acts on the estate's
/// `embedding_provider` manifest key (`"encoder"` registers the span encoder),
/// and eagerly mounts the Corpus ingest queue + drain worker — so a restarted
/// daemon resumes a persisted encode backlog at open, and a standalone
/// `drain` command (which never captures) drains. Rider before mount, encoder
/// activation after the VectorStore is registered.
pub(super) fn wire_glk(
    handle: &EstateHandle,
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    storage: Arc<dyn Storage>,
    now_millis: i64,
    preserve_v2_frozen_configuration: bool,
) -> Result<(), String> {
    let mut guard = lock_coordinator(coord)?;
    let result = if preserve_v2_frozen_configuration {
        guard.wire_glk_substores_readonly(handle, storage, default_ensemble(), now_millis)
    } else {
        guard.wire_glk_substores(handle, storage, default_ensemble(), now_millis)
    };
    result.map_err(|e| format!("wire_glk_substores failed: {e:?}"))
}

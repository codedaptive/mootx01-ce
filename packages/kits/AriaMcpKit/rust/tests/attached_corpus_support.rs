// Test support: an attached whole-content corpus over an estate's LocusKit
// drawers, as a GLK estate runs its own. Its derived index lives in the
// caller's `storage`, kept apart from the estate's storage. Content enters
// through `index_content` of captured drawers: an attached engine refuses `ingest`.

use std::sync::Arc;

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::intake::LocusDrawerContentSource;
use persistence_kit::Storage;

/// An attached whole-content engine over `handle`'s drawers, indexed into `storage`.
pub fn attached_corpus(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    storage: Arc<dyn Storage>,
    models: Vec<EmbeddingModelConfig>,
) -> Arc<CorpusContentEngine> {
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("attached whole-content configuration");
    let source = Arc::new(LocusDrawerContentSource::new(
        coord.estate_for(handle).expect("open estate").clone(),
    ));
    Arc::new(CorpusContentEngine::open(storage, config, source, models).expect("open attached corpus"))
}

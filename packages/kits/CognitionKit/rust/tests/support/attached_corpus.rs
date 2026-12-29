//! The corpus a recipe fixture registers: an attached, whole-content engine
//! over the estate's own storage and its LocusKit drawers, the kind handed to
//! GeniusLocusKit's `register_corpus`. Content enters through
//! `index_content` of drawers already filed: an attached engine refuses
//! `ingest`, and `reindex` walks the estate's active drawers.

use std::sync::Arc;

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::intake::LocusDrawerContentSource;

/// An attached whole-content engine over `handle`'s storage and drawers.
pub fn attached_corpus(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    models: Vec<EmbeddingModelConfig>,
) -> Arc<CorpusContentEngine> {
    let configuration =
        CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent)
            .expect("attached whole-content configuration");
    let source = Arc::new(LocusDrawerContentSource::new(coord.estate_for(handle).expect("open estate").clone()));
    Arc::new(
        CorpusContentEngine::open(
            coord.inventory_snapshot_storage(handle).expect("estate storage"),
            configuration,
            source,
            models,
        )
        .expect("open attached corpus"),
    )
}

// attached_corpus.rs: the attached + whole-content corpus engine a test
// estate runs on, shared by the lib tests and the tests/ program. It is the
// engine shape `register_corpus` accepts.

use std::sync::Arc;

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use persistence_kit::Storage;

use crate::intake::LocusDrawerContentSource;
use crate::{EstateCoordinator, EstateHandle};

/// An attached whole-content engine over `storage`, reading content from the
/// drawers of `handle`'s open estate.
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
    let estate = coord.estate_for(handle).expect("open estate").clone();
    let source = Arc::new(LocusDrawerContentSource::new(estate));
    Arc::new(CorpusContentEngine::open(storage, config, source, models).expect("open attached corpus"))
}

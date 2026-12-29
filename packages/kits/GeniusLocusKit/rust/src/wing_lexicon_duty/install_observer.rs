// EstateCoordinator::install_wing_lexicon_mutation_observer: the observer on Locus's transaction seam.

use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;

use super::WingLexiconMutationObserver;

impl EstateCoordinator {
    /// Installed on Locus's canonical transaction seam. Each source
    /// transaction gets one `WingLexiconMutationSession`: per drawer row it
    /// resolves the old and new wing on the supplied transaction rows and
    /// builds the documents; at finish it folds each wing once. No estate or
    /// second connection is touched while the source write holds the database transaction.
    pub(crate) fn install_wing_lexicon_mutation_observer(&self, handle: &EstateHandle,
        corpus: &std::sync::Arc<corpus_kit::CorpusContentEngine>) {
        use std::sync::Arc;
        let Ok(estate) = self.estate_for(handle) else { return; };
        let (storage, _, _) = corpus.scoped_lsa_resources();
        let observer = Arc::new(WingLexiconMutationObserver { store: Arc::new(WingLexiconStore::new(storage.clone())) });
        estate.install_source_mutation_observer(&storage, observer);
    }
}

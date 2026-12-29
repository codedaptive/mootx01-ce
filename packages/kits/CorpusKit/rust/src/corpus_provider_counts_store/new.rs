// new.rs: `CorpusProviderCountsStore::new`.

use super::CorpusProviderCountsStore;
use persistence_kit::Storage;
use std::sync::Arc;

impl CorpusProviderCountsStore {
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        CorpusProviderCountsStore { storage }
    }
}

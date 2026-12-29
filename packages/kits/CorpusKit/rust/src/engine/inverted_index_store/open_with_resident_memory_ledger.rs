use std::sync::Arc;

use persistence_kit::{ResidentMemoryLedger, Storage};

use super::InvertedIndexStore;
use crate::error::CorpusKitResult;
use crate::open_current_schemas::open_current_schemas;
use crate::schema_profile::inverted_index_declaration;

impl InvertedIndexStore {
    pub fn open_with_resident_memory_ledger(
        storage: &Arc<dyn Storage>,
        ledger: &'static ResidentMemoryLedger,
    ) -> CorpusKitResult<Arc<Self>> {
        open_current_schemas(storage.as_ref(), &[inverted_index_declaration()], &[])?;
        let mut store = Self::new(Arc::clone(storage));
        store.ledger = ledger;
        Ok(Arc::new(store))
    }
}

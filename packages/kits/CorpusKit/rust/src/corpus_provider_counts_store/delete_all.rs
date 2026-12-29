// delete_all.rs: the delete of every counts layout.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{RowStore, StoragePredicate};
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Dependency order for a whole counts reset.
    pub(crate) const COUNTS_TABLES: [&str; 5] = [
        "corpus_provider_count_references",
        "corpus_provider_counts",
        "corpus_provider_vocab",
        "corpus_provider_term_dictionary",
        "corpus_provider_term_payload",
    ];

    /// Clear every present restore layer. Stores below v4 have fewer tables.
    pub fn delete_all(&self) -> CorpusKitResult<()> {
        let mut present = Vec::new();
        for name in Self::COUNTS_TABLES {
            if self.storage.table_exists(name)
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?
            {
                present.push(name);
            }
        }
        self.delete_all_into(&self.storage.row_store(), &present)
    }

    /// Clear the present tables in dependency order through the caller's row handle.
    /// The caller supplies the transaction and establishes ownership of the provider slot.
    pub(crate) fn delete_all_into(
        &self,
        row_store: &Arc<dyn RowStore>,
        present: &[&str],
    ) -> CorpusKitResult<()> {
        // A surviving v4 row would shadow a new counts blob.
        for table in Self::COUNTS_TABLES.into_iter().filter(|name| present.contains(name)) {
            row_store
                .delete(table, &StoragePredicate::IsTrue)
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        }
        Ok(())
    }
}

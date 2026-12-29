// delete_all.rs: `BasisStore::delete_all` and `delete_all_into`.

use super::BasisStore;
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{RowStore, StoragePredicate};
use std::sync::Arc;

impl BasisStore {
    /// Delete every basis part row and every basis metadata row. Used by
    /// `destroy_recall_index` so a destroyed index leaves no trained basis behind.
    pub fn delete_all(&self) -> CorpusKitResult<()> {
        self.delete_all_into(&self.storage.row_store())
    }

    pub(crate) fn delete_all_into(&self, row_store: &Arc<dyn RowStore>) -> CorpusKitResult<()> {
        row_store
            .delete("corpus_provider_basis_meta", &StoragePredicate::IsTrue)
            .map_err(|e| store_unavailable("basis meta delete", e))?;
        row_store
            .delete("corpus_provider_basis", &StoragePredicate::IsTrue)
            .map_err(|e| store_unavailable("basis delete", e))?;
        Ok(())
    }
}

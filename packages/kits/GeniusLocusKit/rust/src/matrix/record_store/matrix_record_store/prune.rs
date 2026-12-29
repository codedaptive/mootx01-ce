// matrix/record_store/matrix_record_store/prune.rs — removes generations that are
// neither kept nor active.
use std::collections::HashSet;
use std::sync::atomic::AtomicBool;

use super::MatrixRecordStore;
use crate::matrix::record_store::helpers::{check_cancel, estate, text};
use crate::matrix::record_store::serializable_transaction::serializable_transaction;
use crate::matrix::record_store::{string, MatrixRecordError};
use crate::matrix::delete_generation::delete_generation;

impl MatrixRecordStore {
    /// Removes every generation of estate `id` that is neither in `keep` nor
    /// active, each with set-based deletes in its own serializable transaction
    /// that first re-reads the active generation. The generation `publish`
    /// replaces is deleted in the publishing transaction: the preceding
    /// generation stays readable until that publish commits and is gone after
    /// it. Abandoned staging waits for this prune.
    pub fn prune(
        &self,
        id: &str,
        keep: &HashSet<String>,
        cancel: &AtomicBool,
    ) -> Result<(), MatrixRecordError> {
        let generations = self.storage.row_store().query(
            "matrix_generations",
            Some(&estate("matrix_generations", id)),
            &[],
            None,
            None,
        )?;
        for row in generations {
            let gen = string(&row.values, "generation")?;
            if keep.contains(&gen) {
                continue;
            }
            check_cancel(cancel)?;
            serializable_transaction(self.storage.as_ref(), &mut |tx| {
                let active = tx.row_store().query(
                    "matrix_state",
                    Some(&estate("matrix_state", id)),
                    &[],
                    Some(1),
                    None,
                )?;
                if active.first().and_then(|r| r.get("active_generation"))
                    == Some(&text(&gen))
                {
                    return Ok(());
                }
                delete_generation(tx.row_store().as_ref(), id, &gen)
            })?;
        }
        Ok(())
    }
}

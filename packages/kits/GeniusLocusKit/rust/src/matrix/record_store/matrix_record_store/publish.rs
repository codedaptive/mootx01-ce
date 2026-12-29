// matrix/record_store/matrix_record_store/publish.rs — makes a ready generation
// active and deletes the one it replaces, in one transaction.
use persistence_kit::*;
use std::sync::atomic::AtomicBool;

use super::MatrixRecordStore;
use crate::matrix::record_store::helpers::{check_cancel, corrupt, estate, generation, text, upsert};
use crate::matrix::record_store::serializable_transaction::serializable_transaction;
use crate::matrix::record_store::MatrixRecordError;
use crate::matrix::delete_generation::delete_generation;

impl MatrixRecordStore {
    pub fn publish(
        &self,
        id: &str,
        gen: &str,
        expected: Option<&str>,
        audit_count: Option<usize>,
        cancel: &AtomicBool,
    ) -> Result<(), MatrixRecordError> {
        serializable_transaction(self.storage.as_ref(), &mut |tx| {
            check_cancel(cancel)?;
            if let Some(n) = audit_count {
                if tx.audit_log().count()? != n {
                    return Err(MatrixRecordError::SourceChanged);
                }
            }
            let state = tx
                .row_store()
                .query(
                    "matrix_state",
                    Some(&estate("matrix_state", id)),
                    &[],
                    Some(1),
                    None,
                )?
                .into_iter()
                .next();
            let mut v = state
                .map(|r| r.values)
                .unwrap_or_else(|| Self::empty_state(id));
            let current = match v.get("active_generation") {
                Some(TypedValue::Text(s)) => Some(s.clone()),
                _ => None,
            };
            if current.as_deref() != expected {
                return Err(MatrixRecordError::PublicationConflict);
            }
            let meta = tx.row_store().query(
                "matrix_generations",
                Some(&generation("matrix_generations", id, gen)),
                &[],
                Some(1),
                None,
            )?;
            if meta.first().map(|r| r.get("phase")) != Some(Some(&text("ready"))) {
                return Err(corrupt("attempt to publish incomplete generation"));
            }
            v.insert("active_generation".into(), text(gen));
            check_cancel(cancel)?;
            upsert(tx.row_store().as_ref(), "matrix_state", v, &["estate_id"])?;
            match current.as_deref() {
                Some(replaced) if replaced != gen => {
                    delete_generation(tx.row_store().as_ref(), id, replaced)
                }
                _ => Ok(()),
            }
        })
    }
}

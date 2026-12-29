// matrix/record_store/matrix_record_store/state.rs — the per-estate state row:
// status, active generation, migration phase and invalidation.
use persistence_kit::*;

use super::MatrixRecordStore;
use crate::matrix::record_store::helpers::{estate, generation, integer, text, upsert, values, watermark, Values};
use crate::matrix::record_store::{string, MatrixRecordError};
use crate::matrix::MatrixRefreshStatus;

impl MatrixRecordStore {
    pub fn status_metadata(&self, id: &str) -> Result<MatrixRefreshStatus, MatrixRecordError> {
        let mut status = MatrixRefreshStatus::default();
        if let Some(state) = self.state(id)? {
            status.migration_phase = string(&state.values, "migration_phase")?;
            status.reclaimed_bytes = integer(&state.values, "reclaimed_bytes")?;
            if let Some(TypedValue::Text(gen)) = state.get("active_generation") {
                status.generation = Some(gen.clone());
                if let Some(meta) = self
                    .storage
                    .row_store()
                    .query(
                        "matrix_generations",
                        Some(&generation("matrix_generations", id, gen)),
                        &[],
                        Some(1),
                        None,
                    )?
                    .first()
                {
                    status.watermark = watermark(&meta.values, "last")?;
                }
            }
        }
        Ok(status)
    }
    pub fn state(&self, id: &str) -> Result<Option<StorageRow>, MatrixRecordError> {
        if self
            .storage
            .current_schema_version_for("GeniusLocusKitMatrixRecords")?
            == 0
        {
            return Ok(None);
        }
        Ok(self
            .storage
            .row_store()
            .query(
                "matrix_state",
                Some(&estate("matrix_state", id)),
                &[],
                Some(1),
                None,
            )?
            .into_iter()
            .next())
    }
    pub(super) fn empty_state(id: &str) -> Values {
        values([
            ("estate_id", text(id.to_lowercase())),
            ("active_generation", TypedValue::Null),
            ("migration_phase", text("complete")),
            ("reclaimed_bytes", TypedValue::Int(0)),
            ("reason", TypedValue::Null),
        ])
    }
    pub fn active_generation(&self, id: &str) -> Result<Option<String>, MatrixRecordError> {
        Ok(self
            .state(id)?
            .and_then(|r| match r.get("active_generation") {
                Some(TypedValue::Text(s)) => Some(s.clone()),
                _ => None,
            }))
    }
    pub fn set_migration(&self, id: &str, phase: &str, reclaimed: i64) -> Result<(), MatrixRecordError> {
        let mut v = self
            .state(id)?
            .map(|r| r.values)
            .unwrap_or_else(|| Self::empty_state(id));
        v.insert("migration_phase".into(), text(phase));
        v.insert("reclaimed_bytes".into(), TypedValue::Int(reclaimed));
        upsert(
            self.storage.row_store().as_ref(),
            "matrix_state",
            v,
            &["estate_id"],
        )
    }
    pub fn invalidate(&self, id: &str) -> Result<(), MatrixRecordError> {
        self.storage
            .row_store()
            .update(
                "matrix_state",
                values([("active_generation", TypedValue::Null)]),
                &estate("matrix_state", id),
            )?;
        Ok(())
    }
}

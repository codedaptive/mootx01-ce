// matrix/record_store/matrix_record_store/stage.rs — writes a tier as a staged
// generation, batch by batch, and marks it ready.
use persistence_kit::*;
use std::sync::atomic::AtomicBool;

use super::MatrixRecordStore;
use crate::matrix::record_store::cell_rows::cell_rows;
use crate::matrix::record_store::helpers::{check_cancel, corrupt, generation, text, upsert, values};
use crate::matrix::record_store::serializable_transaction::serializable_transaction;
use crate::matrix::record_store::{MatrixRecordError, BATCH_SIZE};
use crate::matrix::MatrixTier;

impl MatrixRecordStore {
    pub fn stage(
        &self,
        id: &str,
        tier: &MatrixTier,
        gen: &str,
        now_millis: i64,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<(), MatrixRecordError> {
        let size = tier.field_presence.len()
            + tier.co_occurrence.len()
            + tier.temporal_causality.len()
            + tier.co_occurrence_decayed.len()
            + tier.temporal_causality_decayed.len();
        if size > limit {
            return Err(MatrixRecordError::WorkingSetLimit(
                "matrix cell budget exceeded".into(),
            ));
        }
        check_cancel(cancel)?;
        let mut cells = cell_rows(tier);
        let cell_count = tier.field_presence.len()
            + tier.co_occurrence.len()
            + tier.temporal_causality.len()
            + tier
                .co_occurrence_decayed
                .keys()
                .filter(|k| !tier.co_occurrence.contains_key(k))
                .count()
            + tier
                .temporal_causality_decayed
                .keys()
                .filter(|k| !tier.temporal_causality.contains_key(k))
                .count();
        upsert(
            self.storage.row_store().as_ref(),
            "matrix_generations",
            values([
                ("estate_id", text(id.to_lowercase())),
                ("generation", text(gen)),
                ("phase", text("staging")),
                ("cell_count", TypedValue::Int(cell_count as i64)),
                ("live_row_count", TypedValue::Int(tier.live_row_count)),
                (
                    "last_physical_ms",
                    TypedValue::Int(tier.last_hlc.physical_time),
                ),
                (
                    "last_logical",
                    TypedValue::Int(tier.last_hlc.logical_count as i64),
                ),
                ("last_node", TypedValue::Int(tier.last_hlc.node_id as i64)),
                (
                    "temporal_physical_ms",
                    TypedValue::Int(tier.temporal_watermark_hlc.physical_time),
                ),
                (
                    "temporal_logical",
                    TypedValue::Int(tier.temporal_watermark_hlc.logical_count as i64),
                ),
                (
                    "temporal_node",
                    TypedValue::Int(tier.temporal_watermark_hlc.node_id as i64),
                ),
                ("decayed_as_of_ms", TypedValue::Int(tier.decayed_as_of_ms)),
                ("updated_at", TypedValue::Timestamp(now_millis)),
            ]),
            &["estate_id", "generation"],
        )?;
        loop {
            let batch: Vec<_> = cells.by_ref().take(BATCH_SIZE).collect();
            if batch.is_empty() {
                break;
            }
            check_cancel(cancel)?;
            serializable_transaction(self.storage.as_ref(), &mut |tx| {
                for cell in &batch {
                    let mut v = cell.clone();
                    v.insert("estate_id".into(), text(id.to_lowercase()));
                    v.insert("generation".into(), text(gen));
                    upsert(
                        tx.row_store().as_ref(),
                        "matrix_cells",
                        v,
                        &["estate_id", "generation", "cell_id"],
                    )?;
                }
                Ok(())
            })?;
            std::thread::yield_now();
        }
        if self
            .storage
            .row_store()
            .count("matrix_cells", Some(&generation("matrix_cells", id, gen)))?
            != cell_count
        {
            return Err(corrupt("staging generation cell count mismatch"));
        }
        self.storage.row_store().update(
            "matrix_generations",
            values([("phase", text("ready"))]),
            &generation("matrix_generations", id, gen),
        )?;
        Ok(())
    }
}

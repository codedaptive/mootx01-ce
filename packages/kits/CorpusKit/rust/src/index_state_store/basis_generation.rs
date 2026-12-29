// basis_generation.rs: `CorpusIndexStateStore` global basis-generation counter: read, increment and wraparound sweep.

use super::CorpusIndexStateStore;
use crate::error::CorpusKitError;
use crate::index_state_operational::{clearing_coverage_and_generation, INDEX_GENERATION_MODULUS};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

impl CorpusIndexStateStore {
    // MARK: - Global basis-generation counter

    /// Read the current global basis-generation value (0–15).
    /// Returns 0 when the singleton row does not exist yet.
    pub fn basis_generation(&self) -> Result<i64, CorpusKitError> {
        self.basis_generation_from(&self.storage.row_store())
    }

    /// Read the basis-generation counter through the caller's rows, returning zero for missing or non-integer values.
    pub(crate) fn basis_generation_from(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<i64, CorpusKitError> {
        let rows = rows.query(
            "corpus_bitmap_generation",
            Some(&StoragePredicate::Eq(
                Column::new("corpus_bitmap_generation", "singleton_id"),
                TypedValue::Int(1),
            )),
            &[],
            Some(1),
            None,
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        match rows.first().and_then(|r| r.get("basis_generation")) {
            Some(TypedValue::Int(gen)) => Ok(*gen),
            _ => Ok(0),
        }
    }

    /// Increment the global basis-generation counter, wrapping at 16.
    /// Returns the NEW generation value.
    pub fn increment_basis_generation(&self) -> Result<i64, CorpusKitError> {
        self.increment_basis_generation_into(&self.storage.row_store())
    }

    /// Read and increment the basis-generation counter modulo 16 through the caller's rows.
    pub(crate) fn increment_basis_generation_into(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<i64, CorpusKitError> {
        let current = self.basis_generation_from(rows)?;
        let next = (current + 1) % INDEX_GENERATION_MODULUS;
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("singleton_id".into(), TypedValue::Int(1));
        values.insert("basis_generation".into(), TypedValue::Int(next));
        rows.upsert(
            "corpus_bitmap_generation",
            values,
            &["singleton_id".to_string()],
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(next)
    }

    /// Reset the global basis-generation counter to 0 and clear all coverage
    /// bits and generation stamps from every content row (the wraparound sweep).
    pub fn reset_generation_sweep(&self) -> Result<(), CorpusKitError> {
        self.reset_generation_sweep_into(&self.storage.row_store())
    }

    /// Reset the counter, then scan and clear changed coverage and generation bitmaps through the caller's rows, without a transaction.
    pub(crate) fn reset_generation_sweep_into(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        // Reset the singleton counter to 0.
        let mut gen_values: BTreeMap<String, TypedValue> = BTreeMap::new();
        gen_values.insert("singleton_id".into(), TypedValue::Int(1));
        gen_values.insert("basis_generation".into(), TypedValue::Int(0));
        rows.upsert(
            "corpus_bitmap_generation",
            gen_values,
            &["singleton_id".to_string()],
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        // Clear coverage_mask (bits 4–11) and basis_generation (bits 12–15) from
        // every content row. O(n) scan; rare in practice.
        let all = self.all_states_from(rows)?;
        for state in &all {
            let cleared = clearing_coverage_and_generation(state.operational_bitmap);
            if cleared != state.operational_bitmap {
                self.update_bitmap_into(&state.content_id, cleared, rows)?;
            }
        }
        Ok(())
    }
}

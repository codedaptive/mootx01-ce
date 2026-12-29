use super::{all_in, folded_in, merge_into, stamp_in, Write, ERASURES_TABLE};
use crate::error::CorpusKitResult;
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration};
use std::sync::Arc;
use substrate_types::hlc::HLC;

/// The standalone immutable erasure facts held on one storage instance.
pub struct CorpusErasureStore {
    storage: Arc<dyn Storage>,
}

impl CorpusErasureStore {
    /// The standalone fact declaration. Presence records the fact; there is no boolean
    /// or wall-clock column and no in-place raising of a held fact's stamp.
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new("CorpusKitErasures", 1, vec![TableDeclaration::new(
            ERASURES_TABLE,
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("source_id"),
                ColumnDeclaration::int("physical_time"),
                ColumnDeclaration::int("logical_count"),
                ColumnDeclaration::int("node_id"),
            ],
            vec!["id".to_string()],
        )])
    }

    /// Open a view over storage whose erasure declaration has already been applied.
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }

    /// The maximum held stamp for this source. An unreadable stored fact is an error,
    /// never an absent erasure.
    pub fn erasure_stamp(&self, source_id: &str) -> CorpusKitResult<Option<HLC>> {
        stamp_in(self.storage.row_store().as_ref(), source_id)
    }

    /// Every immutable fact, sorted by source and then full-width stamp.
    pub fn all_erasures(&self) -> CorpusKitResult<Vec<(String, HLC)>> {
        all_in(self.storage.row_store().as_ref())
    }

    /// Insert the source/stamp fact if absent and return the source's folded maximum.
    /// A held fact is never updated, including on duplicate delivery.
    pub fn record_erasure(&self, source_id: &str, stamp: HLC) -> CorpusKitResult<HLC> {
        merge_into(self.storage.row_store().as_ref(), source_id, stamp, Write::Local)
    }

    pub(crate) fn seed_rows(&self) -> CorpusKitResult<Vec<(i64, i32)>> {
        Ok(folded_in(self.storage.row_store().as_ref())?.into_values()
            .map(|stamp| (stamp.physical_time, stamp.logical_count)).collect())
    }
}

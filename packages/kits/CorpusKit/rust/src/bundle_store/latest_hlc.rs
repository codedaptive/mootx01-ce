// latest_hlc.rs: `BundleStore::latest_hlc`, the chunk clock seed read.

use super::BundleStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::TypedValue;
use substrate_types::hlc::HLC;

impl BundleStore {
    /// The greatest persisted chunk stamp by (physical time, logical count), chosen by
    /// `select_chunk_seed` from the full-width columns, or None for an empty estate. The node
    /// of the result is the chunk clock's, 1.
    pub(crate) fn latest_hlc(&self) -> CorpusKitResult<Option<HLC>> {
        let rows = self.storage.row_store()
            .query_projected("chunks", &["physical_time", "logical_count"], None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        // A row whose columns are not integers in range contributes no seed; bodies are never
        // read for seeding.
        let decoded = rows.iter().filter_map(|row| match (row.get("physical_time"), row.get("logical_count")) {
            (Some(TypedValue::Int(physical)), Some(TypedValue::Int(logical))) => {
                i32::try_from(*logical).ok().map(|logical| (*physical, logical))
            }
            _ => None,
        });
        Ok(crate::estate_clock::select_chunk_seed(decoded)
            .map(|(physical, logical)| HLC::new(physical, logical, 1)))
    }
}

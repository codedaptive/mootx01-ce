//! `DerivationStore` commits: `commit`, `commit_replacing_invalid` and the shared rank write.

use std::collections::BTreeMap;
use persistence_kit::{RowStore, TypedValue};
use crate::derivations::*;
use super::helpers::{equals, storage_error};

impl DerivationStore {
    /// Use the domain publication transaction; never open a nested
    /// transaction. An accepted or retained result records this device's rank
    /// for it in `derivation_results.quality_rank`, which the receiver orders
    /// its survivors by when an accepted result disappears.
    pub fn commit(prepared: &PreparedDerivationAcceptance, current_source: &DerivationSourceSnapshot,
        row_store: &dyn RowStore) -> Result<DerivationDisposition, DerivationStoreError> {
        Self::commit_selecting(prepared, current_source, row_store, None)
    }

    /// `commit` for a result that re-derives a work key whose accepted result
    /// `invalid_result_id` failed artifact validation (its `prepare` returned
    /// `Invalid`): while the pointer still names that result, the ranking
    /// tiers are skipped and this result replaces it, whatever the stored
    /// rank or result-ID order, because an invalid result can never be read.
    /// A pointer that names any other result is ranked as `commit` ranks it.
    /// The caller has proved the invalidity; result rows and parts are
    /// immutable, so it cannot change before this transaction. The lattice
    /// worker's re-score uses it.
    pub fn commit_replacing_invalid(prepared: &PreparedDerivationAcceptance, current_source: &DerivationSourceSnapshot,
        row_store: &dyn RowStore, invalid_result_id: &str) -> Result<DerivationDisposition, DerivationStoreError> {
        Self::commit_selecting(prepared, current_source, row_store, Some(invalid_result_id))
    }

    fn commit_selecting(prepared: &PreparedDerivationAcceptance, current_source: &DerivationSourceSnapshot,
        row_store: &dyn RowStore, replacing: Option<&str>) -> Result<DerivationDisposition, DerivationStoreError> {
        let disposition = Self::select(prepared, current_source, row_store, replacing)?;
        if matches!(disposition, DerivationDisposition::Accepted | DerivationDisposition::Retained) {
            row_store.update("derivation_results", BTreeMap::from([("quality_rank".to_string(), TypedValue::Int(prepared.quality_rank))]),
                &equals("derivation_results", "id", &prepared.result.result_id)).map_err(storage_error)?;
        }
        Ok(disposition)
    }
}

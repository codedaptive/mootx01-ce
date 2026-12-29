//! `read_result`: reads and checks a stored derivation result.

use persistence_kit::RowStore;
use crate::derivations::*;
use super::helpers::{blob, row, storage_error, text};

/// The stored result `id` read through `rows` (a transaction's row store
/// included), checked against its own identity and the row's digest; nil when
/// no row has that id. Crate-visible for the qualification proof, which reads a
/// cited receipt through it.
pub(crate) fn read_result(id: &str, rows: &dyn RowStore) -> Result<Option<DerivationResult>,DerivationStoreError> {
    let Some(stored) = row("derivation_results",id,rows).map_err(storage_error)? else { return Ok(None); };
    let bytes = blob(&stored,"envelope").ok_or_else(||DerivationStoreError::Invalid("missing result envelope".into()))?;
    let result: DerivationResult = super::super::received_json::from_slice(bytes).map_err(|e|DerivationStoreError::Invalid(e.to_string()))?;
    if !result.validates_identity()? || result.result_id != id || text(&stored,"result_digest") != Some(result.result_digest.as_str()) {
        return Err(DerivationStoreError::Invalid("stored result identity mismatch".into()));
    }
    Ok(Some(result))
}

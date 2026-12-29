//! The erasure-ledger write for a drawer erased here (an expunge, or an applied peer erase), once per drawer.

use std::collections::BTreeMap;

use persistence_kit::error::StorageResult;
use persistence_kit::row_store::RowStore;
use persistence_kit::types::{Column, TypedValue};
use substrate_types::hlc::HLC;

use crate::id_binding::text_id_eq;

/// Record that `drawer_id` was erased, at `erased_hlc`, unless the
/// append-only `erasure_ledger` already holds it (a drawer erased before).
/// The ledger is read first rather than the duplicate key swallowed, because
/// a failed statement aborts the whole transaction on PostgreSQL.
///
/// The read uses the shared id lookup. `drawer_id` may be a `drawers` row's
/// stored key, but the ledger is another table and can hold that drawer under
/// its other spelling (a peer's erase is recorded as sent, and an expunge walks
/// both physical copies of one UUID). An id the ledger holds in any spelling
/// (LOCUSKIT_SPEC § ID binding) is not recorded again, as the inbound seam's
/// probe does.
pub(crate) fn record_erasure(rows: &dyn RowStore, drawer_id: &str, erased_hlc: HLC) -> StorageResult<()> {
    let held = rows.query("erasure_ledger",
        Some(&text_id_eq(Column::new("erasure_ledger", "drawer_id"), drawer_id)),
        &[], Some(1), None)?;
    if held.is_empty() {
        rows.insert("erasure_ledger", BTreeMap::from([
            ("drawer_id".to_string(), TypedValue::Text(drawer_id.to_string())),
            ("erased_hlc".to_string(), TypedValue::Hlc(erased_hlc)),
        ]))?;
    }
    Ok(())
}

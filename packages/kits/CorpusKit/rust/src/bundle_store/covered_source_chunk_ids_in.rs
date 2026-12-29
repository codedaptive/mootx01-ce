// covered_source_chunk_ids_in.rs: `covered_source_chunk_ids_in`, the held chunk keys a source frontier covers.

use super::stored_chunk_id;
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// Exact held chunk keys covered by the folded source frontier, including unreadable stamps.
/// Local expunge and inbound erasure use these same keys for scrub, drop and fencing.
pub(crate) fn covered_source_chunk_ids_in(rows: &dyn RowStore, source_id: &str, frontier: HLC) -> CorpusKitResult<Vec<Uuid>> {
    let predicate = StoragePredicate::Eq(
        Column::new("chunks", "source_id"),
        TypedValue::Text(source_id.to_string()),
    );
    let held = rows
        .query_projected("chunks", &["id", "physical_time", "logical_count", "node_id"], Some(&predicate), &[], None, None)
        .map_err(|e| store_unavailable("covered source chunks read", e))?;
    held.iter()
        .filter(|row| crate::erasure_store::row_stamp(&row.values).is_none_or(|stamp| stamp <= frontier))
        .map(stored_chunk_id).collect()
}

// held_source_stamp_in.rs: `held_source_stamp_in`, the greatest held chunk stamp of a source.

use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use substrate_types::hlc::HLC;

/// The greatest full-width stamp over the chunks of `source_id` held in `rows`, whatever
/// device stamped them, or `None` when none has a readable stamp. `Corpus::expunge` raises the
/// chunk clock to it before minting, so the erasure stamp is after every chunk of the source
/// the device holds. A chunk whose stamp cannot be read is left out: the bounded scrub counts
/// it as covered anyway.
pub(crate) fn held_source_stamp_in(rows: &dyn RowStore, source_id: &str) -> CorpusKitResult<Option<HLC>> {
    let predicate = StoragePredicate::Eq(
        Column::new("chunks", "source_id"),
        TypedValue::Text(source_id.to_string()),
    );
    let held = rows
        .query_projected("chunks", &["physical_time", "logical_count", "node_id"], Some(&predicate), &[], None, None)
        .map_err(|e| store_unavailable("held source stamp read", e))?;
    Ok(held.iter().filter_map(|row| crate::erasure_store::row_stamp(&row.values)).max())
}

// scrub_source_in.rs: Scrub chunk text and hashes covered by an erasure stamp.

use super::{rollup_corpus_merkle_root, BundleStore};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

impl BundleStore {
    // ── Hard-delete erasure ──

    /// Clear text and hashes and recompute the source root. A retained hash would
    /// confirm a guess at the destroyed text. Scrub only chunks of `source_id` covered by
    /// `erasure` (chunk stamp at or before it, on physical time, logical count, node). A
    /// chunk whose stamp columns cannot be read counts as covered. `Corpus::expunge` and the
    /// inbound seam apply the same rule inside their own transactions (`scrub_source_in`).
    /// Returns the number of chunk rows scrubbed.
    pub fn scrub_covered(&self, source_id: &str, erasure: HLC) -> CorpusKitResult<usize> {
        scrub_source_in(self.storage.row_store().as_ref(), source_id, erasure)
    }
}

/// Scrub chunks of `source_id` stamped at or before `erasure` and recompute the source root.
/// Unreadable stamps count as covered so they never keep erased text. A scrubbed chunk has
/// `text` "" and `content_hash` NULL; every other column is unchanged. Returns the number
/// of rows the update matched.
pub(crate) fn scrub_source_in(rows: &dyn RowStore, source_id: &str, erasure: HLC) -> CorpusKitResult<usize> {
    let predicate = StoragePredicate::Eq(
        Column::new("chunks", "source_id"),
        TypedValue::Text(source_id.to_string()),
    );
    let held = rows
        .query_projected("chunks", &["id", "physical_time", "logical_count", "node_id"], Some(&predicate), &[], None, None)
        .map_err(|e| store_unavailable("scrub source read", e))?;
    let covered: Vec<TypedValue> = held
        .iter()
        .filter(|row| crate::erasure_store::row_stamp(&row.values).is_none_or(|stamp| stamp <= erasure))
        .filter_map(|row| row.get("id").cloned())
        .collect();
    let mut set = BTreeMap::new();
    set.insert("text".to_string(), TypedValue::Text(String::new()));
    set.insert("content_hash".to_string(), TypedValue::Null);
    let scrubbed = persistence_kit::update_in_chunks(
        rows,
        "chunks",
        &set,
        &Column::new("chunks", "id"),
        &covered,
        None,
    )
    .map_err(|e| store_unavailable("scrub source update", e))?;
    rollup_corpus_merkle_root(source_id, rows)?;
    Ok(scrubbed)
}

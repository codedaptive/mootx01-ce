// codechi:test rit
// capture_inventory over a Corpus build: every derived table's row count, and deterministic folds across builds.
use corpus_kit::Corpus;
use persistence_kit::database_inventory::capture_inventory;
use persistence_kit::Storage;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::serial::shared_lock;

use super::support::*;

// ── 5. Inventory baseline over a deterministic build ─────────────────────

#[test]
fn inventory_baseline_identifies_every_derived_table() {
    let _guard = shared_lock();

    fn build() -> (Corpus, Arc<dyn Storage>) {
        let (corpus, storage) = make_corpus_with_storage();
        corpus
            .ingest("Alpha content for drawer one.", "drawer-1", NOW_MILLIS)
            .expect("ingest 1");
        corpus
            .ingest("Beta content for drawer two.", "drawer-2", NOW_MILLIS)
            .expect("ingest 2");
        (corpus, storage)
    }

    // hlc, the full-width stamp columns that mirror it (physical_time, logical_count, node_id)
    // and created_at are excluded so the baseline is comparable across capture instants.
    let mut exclusions: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    exclusions.insert(
        "chunks".to_string(),
        ["hlc", "physical_time", "logical_count", "node_id", "created_at"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
    );

    // The BM25 postings (iix_*) live in the estate storage, so
    // the inventory covers them beside the content copy and the vector lane.
    let (_corpus1, storage1) = build();
    let tables = ["chunks", "corpus_metadata", "vectors", "removed_sources", "iix_doclens"];
    let inventory = capture_inventory(&storage1, &tables, &exclusions).expect("inventory");
    let by_table: BTreeMap<&str, _> = inventory
        .iter()
        .map(|inv| (inv.table.as_str(), inv))
        .collect();
    assert_eq!(by_table["chunks"].row_count, 2);
    assert_eq!(by_table["corpus_metadata"].row_count, 2);
    // Binary engram row per chunk; a float row (vector_index=1) is also stored.
    assert_eq!(by_table["vectors"].row_count, 2 * LANES_PER_ITEM);
    assert_eq!(by_table["removed_sources"].row_count, 0);
    // One document-length row per chunk.
    assert_eq!(by_table["iix_doclens"].row_count, 2);

    // Determinism: an identical build in a fresh estate produces the SAME
    // folds for the content-addressed tables (timestamps excluded) — the
    // property migration baselines rely on.
    let (_corpus2, storage2) = build();
    let content_tables = ["chunks"];
    let inv1 = capture_inventory(&storage1, &content_tables, &exclusions).expect("inv1");
    let inv2 = capture_inventory(&storage2, &content_tables, &exclusions).expect("inv2");
    assert_eq!(inv1, inv2);
}

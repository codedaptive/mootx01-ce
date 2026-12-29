// codechi:test zut
use super::*;

// ── Tests ───────────────────────────────────────────────────────────────────

#[test]
fn references_for_two_thousand_ids() {
    // 2,000 distinct IDs span three IN_LIST_CHUNK_SIZE (900) batches; a stored
    // reference every 20 ids, the last id included, puts some in each batch.
    let stored = sparse_subset(2_000);
    let (store, _scratch) = seeded_store_at(&stored);
    lookup(&store, 2_000, &stored);
}

// VARIABLE_CEILING_IDS (33,000) must exceed SQLite's 32,766-variable ceiling
// to prove that references_for splits the lookup into IN_LIST_CHUNK_SIZE batches.
// A stored reference every 330 ids, the last id included: 101 rows across the
// whole bound list.
#[test]
fn references_for_forty_thousand_ids() {
    let stored = sparse_subset(VARIABLE_CEILING_IDS);
    let (store, _scratch) = seeded_store_at(&stored);
    lookup(&store, VARIABLE_CEILING_IDS, &stored);
}

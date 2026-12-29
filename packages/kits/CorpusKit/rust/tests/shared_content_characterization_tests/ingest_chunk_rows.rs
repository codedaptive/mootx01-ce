// codechi:test rit
// Corpus::ingest: the verbatim text copy in `chunks` and the unconditional Chunker split.
use persistence_kit::TypedValue;
use std::collections::BTreeSet;

use crate::serial::shared_lock;

use super::support::*;

// ── 1. Verbatim text copy ────────────────────────────────────────────────

#[test]
fn ingest_copies_verbatim_text_into_chunk_rows() {
    let _guard = shared_lock();
    let (corpus, storage) = make_corpus_with_storage();
    let text = "The drawer is the canonical content row in a GLK estate.";
    corpus.ingest(text, "drawer-1", NOW_MILLIS).expect("ingest");

    let rows = storage
        .row_store()
        .query("chunks", None, &[], None, None)
        .expect("query chunks");
    assert_eq!(rows.len(), 1);
    // CURRENT-BEHAVIOR: the verbatim source text is duplicated into the
    // chunks table — the second content projection.
    match rows[0].get("text") {
        Some(TypedValue::Text(stored)) => assert_eq!(stored, text),
        other => panic!("chunk row has no text column: {other:?}"),
    }

    // The copy is rooted through corpus_metadata (a per-source Merkle root
    // over the COPIED text, parallel to the Drawer root).
    let metadata_count = storage
        .row_store()
        .count("corpus_metadata", None)
        .expect("count corpus_metadata");
    assert_eq!(metadata_count, 1);
}

// ── 2. Chunker on the default path ───────────────────────────────────────

#[test]
fn chunker_splits_long_documents_into_chunk_rows() {
    let _guard = shared_lock();
    let (corpus, storage) = make_corpus_with_storage();
    let text = "Chunking splits long documents into overlapping windows. ".repeat(70);
    corpus
        .ingest(&text, "drawer-long", NOW_MILLIS)
        .expect("ingest");

    let rows = storage
        .row_store()
        .query("chunks", None, &[], None, None)
        .expect("query chunks");
    // CURRENT-BEHAVIOR: passage production is unconditional — there is no
    // whole-content mode.
    assert!(rows.len() > 1, "expected multiple chunks, got {}", rows.len());

    let mut offsets = BTreeSet::new();
    for row in &rows {
        if let Some(TypedValue::Int(offset)) = row.get("start_offset") {
            offsets.insert(*offset);
        }
    }
    assert!(offsets.contains(&0));
    assert_eq!(offsets.len(), rows.len(), "chunk offsets must be distinct");
}

// codechi:test rit
// Recall index identity: chunk-UUID keys in every lane and the source_ids_for_chunks translation join.
use persistence_kit::TypedValue;
use std::collections::BTreeSet;
use uuid::Uuid;

use crate::serial::shared_lock;

use super::support::*;

// ── 3. Chunk-UUID identity lane + translation join ───────────────────────

#[test]
fn recall_index_keys_are_chunk_uuids_requiring_translation() {
    let _guard = shared_lock();
    let (corpus, storage) = make_corpus_with_storage();
    let source_id = "drawer-identity";
    corpus
        .ingest(
            "Identity crosses every lane as the drawer id.",
            source_id,
            NOW_MILLIS,
        )
        .expect("ingest");

    // Vector rows and the BM25 postings (iix_* tables in the estate storage)
    // are keyed by chunk UUIDs, not the source ID.
    let posting_rows = storage
        .row_store()
        .query("iix_doclens", None, &[], None, None)
        .expect("query postings");
    assert!(!posting_rows.is_empty());
    for row in &posting_rows {
        let Some(TypedValue::Text(item_id)) = row.get("item_id") else {
            panic!("posting row without an item id");
        };
        assert_ne!(item_id, source_id);
        Uuid::parse_str(item_id).expect("posting item key is a chunk UUID");
    }
    let vector_rows = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors");
    assert!(!vector_rows.is_empty());
    let mut chunk_ids = Vec::new();
    for row in &vector_rows {
        if let Some(TypedValue::Text(item_id)) = row.get("item_id") {
            assert_ne!(item_id, source_id);
            let uuid = Uuid::parse_str(item_id).expect("vector item key is a chunk UUID");
            if !chunk_ids.contains(&uuid) {
                chunk_ids.push(uuid);
            }
        }
    }
    assert!(!chunk_ids.is_empty());

    // CURRENT-BEHAVIOR: hydrating a hit back to its Drawer requires the
    // chunk→source translation join.
    let translated = corpus.source_ids_for_chunks(&chunk_ids);
    let sources: BTreeSet<&String> = translated.values().collect();
    assert_eq!(sources.len(), 1);
    assert_eq!(*sources.iter().next().unwrap(), source_id);
}

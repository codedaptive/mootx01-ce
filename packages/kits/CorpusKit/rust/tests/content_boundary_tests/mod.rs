// Content boundary tests, one subject per child module (declared at the end of this file).
//! Content-boundary, schema-profile, and checkpoint coverage.
//!
//! The conformance harness checks the standalone `CorpusDocumentStore`
//! against the source/store contract.

use corpus_kit::{
    attached_component_declarations, attached_excluded_tables, content_digest, standalone_component_declarations,
    CorpusContentChange, CorpusContentChangeBatch, CorpusContentConfiguration,
    CorpusContentSource, CorpusContentStore, CorpusDocumentStore,
    CorpusIndexState, CorpusIndexStateStore, CorpusIndexUnitPolicy, CorpusOperatingMode,
};
#[cfg(feature = "standalone-passages")]
use corpus_kit::CorpusKitError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use std::sync::Arc;
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

const NOW: i64 = 1_700_000_000_000;

fn in_memory_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

fn exercise_content_store_conformance(store: &dyn CorpusContentStore) {
    // 1. Fresh put → revision 1, correct digest, verbatim text back.
    let text_a1 = "The first canonical document.";
    let rec_a1 = store.put(text_a1, "doc-a", NOW).expect("put a1");
    assert_eq!(rec_a1.revision, 1);
    assert_eq!(rec_a1.digest, content_digest(text_a1));
    assert_eq!(store.record("doc-a").unwrap(), Some(rec_a1.clone()));

    // 2. Idempotent re-put: identical text → same record, NO new change.
    let rec_a1_again = store.put(text_a1, "doc-a", NOW).expect("re-put a1");
    assert_eq!(rec_a1_again, rec_a1);
    assert_eq!(store.changes(None, 100).unwrap().changes.len(), 1);

    // 3. Changed text → revision bump + new digest + journaled upsert.
    let text_a2 = "The first canonical document, revised.";
    let rec_a2 = store.put(text_a2, "doc-a", NOW).expect("put a2");
    assert_eq!(rec_a2.revision, 2);
    assert_ne!(rec_a2.digest, rec_a1.digest);

    // A second document for enumeration/pagination coverage.
    store
        .put("A second document.", "doc-b", NOW)
        .expect("put b");
    assert_eq!(store.active_content_ids().unwrap(), vec!["doc-a", "doc-b"]);

    // 4. Remove → record gone, remove change carries the removed revision.
    store.remove("doc-b", NOW).expect("remove b");
    assert_eq!(store.record("doc-b").unwrap(), None);
    assert_eq!(store.active_content_ids().unwrap(), vec!["doc-a"]);
    store.remove("doc-b", NOW).expect("remove absent is no-op");

    // 5. Feed contents in order.
    let all = store.changes(None, 100).unwrap();
    assert_eq!(
        all.changes,
        vec![
            CorpusContentChange::Upsert {
                id: "doc-a".into(),
                revision: 1,
                digest: rec_a1.digest.clone()
            },
            CorpusContentChange::Upsert {
                id: "doc-a".into(),
                revision: 2,
                digest: rec_a2.digest.clone()
            },
            CorpusContentChange::Upsert {
                id: "doc-b".into(),
                revision: 1,
                digest: content_digest("A second document.")
            },
            CorpusContentChange::Remove {
                id: "doc-b".into(),
                revision: 1
            },
        ]
    );

    // 6. Cursor pagination: limit-1 pages walk the same feed; re-reading a
    //    cursor is stable; the final cursor yields an empty batch.
    let mut cursor: Option<String> = None;
    let mut paged: Vec<CorpusContentChange> = Vec::new();
    for _ in 0..4 {
        let page = store.changes(cursor.as_deref(), 1).unwrap();
        assert_eq!(page.changes.len(), 1);
        let reread = store.changes(cursor.as_deref(), 1).unwrap();
        assert_eq!(reread, page);
        paged.extend(page.changes.clone());
        cursor = page.next_cursor;
    }
    assert_eq!(paged, all.changes);
    assert_eq!(
        store.changes(cursor.as_deref(), 1).unwrap(),
        CorpusContentChangeBatch::empty()
    );

    // 7. Digests are digests, never content.
    for change in &all.changes {
        if let CorpusContentChange::Upsert { digest, .. } = change {
            assert_eq!(digest.len(), 64);
            assert!(digest.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }
}

mod store_contract;
mod configuration;
mod schema_profiles;
mod index_state_checkpoints;

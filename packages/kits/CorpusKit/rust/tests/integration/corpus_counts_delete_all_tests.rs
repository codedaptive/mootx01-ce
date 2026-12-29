// codechi:test rit
use crate::scratch::ScratchDir;
use crate::shared_rows_retained_index::open_sqlite;
use corpus_kit::corpus_provider_counts_store::{CorpusProviderCountsStore, PersistedCounts};

#[test]
fn delete_all_clears_every_layout() {
    let scratch = ScratchDir::new("counts-delete-all");
    let storage = open_sqlite(&scratch.file("estate.sqlite3"));
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();
    let store = CorpusProviderCountsStore::new(storage.clone());
    let rs = storage.row_store();

    store.upsert(&PersistedCounts {
        model_id: "random-indexing-v1".into(),
        model_version: "1".into(),
        counts: b"blob".to_vec(),
        document_count: 1,
        vocab_size: 1,
        updated_at_millis: 1_700_000_000_000,
    }).unwrap();
    store.replace_vocab_into("random-indexing-v1", "1",
        &[("legacy".to_string(), vec![9u8])], &rs).unwrap();
    store.replace_term_payloads_into("random-indexing-v1",
        &[("modern".to_string(), vec![7u8])], &rs).unwrap();
    assert_eq!(store.load_term_payloads("random-indexing-v1").unwrap().len(), 1);
    assert_eq!(store.load_vocab("random-indexing-v1", "1").unwrap().len(), 1);

    store.delete_all().unwrap();

    assert!(store.load_term_payloads("random-indexing-v1").unwrap().is_empty(),
        "v4 payloads must not survive delete_all — stale v4 shadows the restore path");
    assert!(store.load_vocab("random-indexing-v1", "1").unwrap().is_empty(),
        "v3 vocab must not survive delete_all");
    assert_eq!(rs.count("corpus_provider_term_dictionary", None).unwrap(), 0,
        "dictionary rows must not survive delete_all");
}

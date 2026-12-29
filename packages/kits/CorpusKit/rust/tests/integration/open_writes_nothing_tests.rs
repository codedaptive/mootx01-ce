// Past 150 lines: these related reopen scenarios share one integration test file.
use std::collections::BTreeMap;
use std::sync::Arc;
use corpus_kit::{Corpus, CorpusIndexStateStore, EmbeddingModelConfig};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use crate::open_writes_nothing_fixtures::{concrete, deletion_of, open_recorded_engine, recording, release, root, tombstone, tombstone_update, REMOVED};
use crate::scratch::ScratchDir;
use crate::sync_engine_state_fixtures::{chunk_ids, hold_erasure_of, SOURCE_S, TEXT_S, T_EXPUNGE, T_INGEST};

#[test]
fn clean_populated_corpus_open_writes_nothing() {
    let scratch = ScratchDir::new("clean-corpus-open");
    let path = scratch.file("estate.sqlite3");
    let storage: Arc<dyn Storage> = concrete(&path);
    let corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    for (source, text) in [(SOURCE_S, TEXT_S), ("source-live-a", "lantern ferry harbour"), ("source-live-b", "orchard meadow garden")] {
        corpus.ingest(text, source, T_INGEST).unwrap();
    }
    corpus.expunge(SOURCE_S, T_EXPUNGE).unwrap();
    drop(corpus);

    let (base, recorder) = recording(&path);
    let before = base.repair_connection_total_changes();
    let storage: Arc<dyn Storage> = recorder.clone();
    let _corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let writes = recorder.writes.lock().unwrap().clone();
    let delta = base.repair_connection_total_changes() - before;
    assert!(writes.is_empty() && delta == 0, "clean open must not write: delta={delta}, writes={writes:#?}");
}

#[test]
fn missing_or_stale_merkle_root_written_once_on_open() {
    let scratch = ScratchDir::new("repair-merkle-open");
    let path = scratch.file("estate.sqlite3");
    let base = concrete(&path);
    let storage: Arc<dyn Storage> = base.clone();
    let corpus = Corpus::open_many(storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap();
    for (source, text) in [("missing", "lantern ferry harbour"), ("stale", "orchard meadow garden"), ("current", "river bridge stone")] {
        corpus.ingest(text, source, T_INGEST).unwrap();
    }
    drop(corpus);
    let corpus = Corpus::open_many(storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let expected = [("missing", root(storage.as_ref(), "missing")), ("stale", root(storage.as_ref(), "stale"))];
    assert!(expected.iter().all(|(_, value)| matches!(value, TypedValue::Blob(bytes) if bytes.len() == 32)));
    let wrong = TypedValue::Blob(vec![0xa5; 32]);
    assert_ne!(wrong, expected[1].1);
    drop(corpus);
    let predicate = |source: &str| StoragePredicate::Eq(Column::new("corpus_metadata", "source_id"), TypedValue::Text(source.into()));
    assert_eq!(storage.row_store().delete("corpus_metadata", &predicate("missing")).unwrap(), 1);
    assert_eq!(storage.row_store().update("corpus_metadata", BTreeMap::from([("merkle_root".into(), wrong)]), &predicate("stale")).unwrap(), 1);
    drop(storage);
    drop(base);

    let (base, recorder) = recording(&path);
    let storage: Arc<dyn Storage> = recorder.clone();
    let corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let writes = recorder.writes.lock().unwrap().clone();
    assert_eq!(writes.len(), 2, "repair must write exactly twice: {writes:#?}");
    for (source, value) in &expected {
        assert_eq!(writes.iter().filter(|write| write.op == "upsert" && write.table == "corpus_metadata"
            && write.values.get("source_id") == Some(&TypedValue::Text((*source).into()))
            && write.values.get("merkle_root") == Some(value)).count(), 1, "unexpected repair writes: {writes:#?}");
        assert_eq!(&root(base.as_ref(), source), value);
    }
    drop(corpus);
    drop(recorder);
    drop(base);

    let (base, recorder) = recording(&path);
    let before = base.repair_connection_total_changes();
    let storage: Arc<dyn Storage> = recorder.clone();
    let _corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let writes = recorder.writes.lock().unwrap().clone();
    let delta = base.repair_connection_total_changes() - before;
    assert!(writes.is_empty() && delta == 0, "second open must not write: delta={delta}, writes={writes:#?}");
}

#[test]
fn clean_engine_open_with_held_foreign_claim_writes_nothing() {
    let scratch = ScratchDir::new("held-claim-open");
    let path = scratch.file("estate.sqlite3");
    tombstone(&path);

    let (base, recorder) = recording(&path);
    let before = base.repair_connection_total_changes();
    let _engine = open_recorded_engine(&recorder);
    let writes = recorder.writes.lock().unwrap().clone();
    let delta = base.repair_connection_total_changes() - before;
    assert!(writes.is_empty() && delta == 0, "held claim leaves no cleanup owed: delta={delta}, writes={writes:#?}");
}

#[test]
fn pending_erasure_open_writes_only_that_cleanup() {
    let scratch = ScratchDir::new("pending-erasure-open");
    let path = scratch.file("estate.sqlite3");
    let storage: Arc<dyn Storage> = concrete(&path);
    let corpus = Corpus::open_many(storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap();
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).unwrap();
    corpus.ingest("live source survives", "source-live", T_INGEST).unwrap();
    let covered = chunk_ids(&storage, SOURCE_S);
    assert!(!covered.is_empty(), "fixture has covered chunks");
    hold_erasure_of(&storage, SOURCE_S, "pending-erasure-receipt", T_EXPUNGE);
    for table in ["iix_doclens", "vectors"] {
        let predicate = StoragePredicate::Eq(Column::new(table, "item_id"), TypedValue::Text(covered[0].to_string()));
        assert!(storage.row_store().count(table, Some(&predicate)).unwrap() > 0, "fixture still owes {table} cleanup");
    }
    drop(corpus);
    drop(storage);

    let (base, recorder) = recording(&path);
    let storage: Arc<dyn Storage> = recorder.clone();
    let corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let writes = recorder.writes.lock().unwrap().clone();
    let ids: Vec<String> = covered.iter().flat_map(|id| [id.to_string(), id.to_string().to_uppercase()]).collect();
    assert!(!writes.is_empty(), "owed erasure must write");
    assert!(writes.iter().all(|write| deletion_of(write, &["iix_termfreqs", "iix_doclens", "vectors"], &ids)), "unexpected erasure writes: {writes:#?}");
    for table in ["iix_termfreqs", "iix_doclens", "vectors"] {
        for id in &ids {
            let predicate = StoragePredicate::Eq(Column::new(table, "item_id"), TypedValue::Text(id.clone()));
            assert_eq!(base.row_store().count(table, Some(&predicate)).unwrap(), 0, "covered {table} row remains for {id}");
        }
    }
    drop(corpus);
    drop(recorder);

    let (base, recorder) = recording(&path);
    let before = base.repair_connection_total_changes();
    let storage: Arc<dyn Storage> = recorder.clone();
    let _corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let writes = recorder.writes.lock().unwrap().clone();
    let delta = base.repair_connection_total_changes() - before;
    assert!(writes.is_empty() && delta == 0, "second open must not write: delta={delta}, writes={writes:#?}");
}

#[test]
fn pending_tombstone_release_open_writes_only_that_cleanup() {
    let scratch = ScratchDir::new("released-claim-open");
    let path = scratch.file("estate.sqlite3");
    let original_bitmap = tombstone(&path);
    let base: Arc<dyn Storage> = concrete(&path);
    // A fresh storage registers its declarations before the foreign claim is released.
    let engine = crate::setup::open_engine(&base);
    release(base.clone());
    drop(engine);
    drop(base);

    let (base, recorder) = recording(&path);
    let engine = open_recorded_engine(&recorder);
    let writes = recorder.writes.lock().unwrap().clone();
    let ids = vec![REMOVED.to_string()];
    assert!(!writes.is_empty(), "released retained family must be cleaned up");
    assert!(writes.iter().all(|write| deletion_of(write, &["vectors"], &ids) || tombstone_update(write)), "unexpected release writes: {writes:#?}");
    let predicate = StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(REMOVED.into()));
    assert_eq!(base.row_store().count("vectors", Some(&predicate)).unwrap(), 0, "released vectors remain");
    let storage: Arc<dyn Storage> = base.clone();
    let state = CorpusIndexStateStore::new(storage).state(REMOVED).unwrap().unwrap();
    assert_eq!(state.operational_bitmap, original_bitmap & !(1 << 16), "release must clear only the retained bit");
    drop(engine);
    drop(recorder);

    let (base, recorder) = recording(&path);
    let before = base.repair_connection_total_changes();
    let _engine = open_recorded_engine(&recorder);
    let writes = recorder.writes.lock().unwrap().clone();
    let delta = base.repair_connection_total_changes() - before;
    assert!(writes.is_empty() && delta == 0, "second open must not write: delta={delta}, writes={writes:#?}");
}

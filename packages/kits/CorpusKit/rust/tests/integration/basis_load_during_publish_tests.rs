use std::collections::BTreeMap;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use corpus_kit::{BasisStore, PersistedBasis};
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, IsolationLevel, SqliteStorage, Storage, StoragePredicate, TypedValue};

#[test]
fn load_during_publish_returns_a_whole_basis() {
    let scratch = crate::scratch::ScratchDir::new("basis-load-publish");
    let concrete = Arc::new(SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: scratch.file("estate.sqlite"), busy_timeout_secs: 5.0 },
    )).unwrap());
    let storage: Arc<dyn Storage> = concrete.clone();
    storage.migrate(&BasisStore::schema_declaration()).unwrap();
    let store = Arc::new(BasisStore::with_chunk_limit(Arc::clone(&storage), 16));
    let old = PersistedBasis {
        model_id: "model".into(), model_version: "1".into(), basis: vec![1; 50],
        trained_at_secs: 1_750_000_000, trained_chunk_count: 5,
    };
    let new = PersistedBasis {
        model_id: "model".into(), model_version: "1".into(), basis: vec![2; 65],
        trained_at_secs: 1_750_000_060, trained_chunk_count: 8,
    };
    store.upsert(&old).unwrap();
    let (tx, rx) = mpsc::channel();
    let mut reader = None;
    let mut early = None;
    let mut reached = false;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let rows = txn.row_store();
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new("corpus_provider_basis", "model_id"), TypedValue::Text(new.model_id.clone())),
            StoragePredicate::Eq(Column::new("corpus_provider_basis", "model_version"), TypedValue::Text(new.model_version.clone())),
        ]);
        rows.delete("corpus_provider_basis", &predicate)?;
        let metadata = BTreeMap::from([
            ("model_id".to_string(), TypedValue::Text(new.model_id.clone())),
            ("model_version".to_string(), TypedValue::Text(new.model_version.clone())),
            ("trained_at".to_string(), TypedValue::Timestamp(new.trained_at_secs * 1000)),
            ("trained_chunk_count".to_string(), TypedValue::Int(new.trained_chunk_count as i64)),
        ]);
        rows.upsert("corpus_provider_basis_meta", metadata.clone(), &["model_id".into(), "model_version".into()])?;
        let reader_store = Arc::clone(&store);
        let sender = tx.clone();
        reader = Some(std::thread::spawn(move || {
            sender.send(reader_store.load("model", "1")).unwrap();
        }));
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            match rx.try_recv() {
                Ok(result) => { early = Some(result); reached = true; break; }
                Err(mpsc::TryRecvError::Disconnected) => panic!("reader channel disconnected"),
                Err(mpsc::TryRecvError::Empty) => {}
            }
            if concrete.gate_waiter_count() > 0 {
                reached = true;
                break;
            }
            if Instant::now() >= deadline { break; }
            std::thread::sleep(Duration::from_millis(5));
        }
        for (index, chunk) in new.basis.chunks(16).enumerate() {
            let mut part = metadata.clone();
            part.insert("part_index".into(), TypedValue::Int(index as i64));
            part.insert("basis".into(), TypedValue::Blob(chunk.to_vec()));
            rows.insert("corpus_provider_basis", part)?;
        }
        Ok(())
    }).unwrap();
    let loaded = early.unwrap_or_else(|| rx.recv_timeout(Duration::from_secs(30)).unwrap()).unwrap();
    reader.unwrap().join().unwrap();
    assert!(reached, "reader neither finished nor parked at the transaction gate within 30 seconds");
    assert!(loaded == Some(old) || loaded == Some(new), "load returned a missing or partial basis: {loaded:?}");
    storage.close().unwrap();
}

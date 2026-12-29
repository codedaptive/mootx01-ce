// codechi:test rit
//! The source-mutation observer opens one session per source transaction,
//! reports each changed drawer row to it, and finishes it once on the
//! transaction's own rows before commit; a failing block skips `finish`.
use super::*;

#[test]
fn one_session_sees_every_row_then_finishes_once_before_commit() {
    let log = Arc::new(Log::default());
    let (store, ids) = seeded(log.clone());
    store.inner.source_transaction(IsolationLevel::Serializable, 1_700_000_000_000, &mut |tx| {
        for id in &ids {
            let values = BTreeMap::from([("content".to_string(), TypedValue::Text("edited".into()))]);
            tx.row_store().update("drawers", values, &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone())))?;
        }
        Ok(())
    }).unwrap();
    let events = log.events.lock().unwrap().clone();
    let mut want = vec!["session".to_string()];
    want.extend(ids.iter().map(|id| format!("observe {id} {id}")));
    want.push("finish 3".into());
    assert_eq!(events, want);
}

#[test]
fn a_failing_block_skips_finish_and_rolls_back() {
    let log = Arc::new(Log { events: Mutex::new(Vec::new()), fail_on_observe: true });
    let (store, ids) = seeded(log.clone());
    let result = store.inner.source_transaction(IsolationLevel::Serializable, 1_700_000_000_000, &mut |tx| {
        let values = BTreeMap::from([("content".to_string(), TypedValue::Text("edited".into()))]);
        tx.row_store().update("drawers", values, &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(ids[0].clone())))?;
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(log.events.lock().unwrap().clone(), vec!["session".to_string()]);
    let unchanged = store.inner.storage.row_store().count("drawers", Some(&StoragePredicate::Eq(
        Column::new("drawers", "content"), TypedValue::Text("edited".into())))).unwrap();
    assert_eq!(unchanged, 0);
}

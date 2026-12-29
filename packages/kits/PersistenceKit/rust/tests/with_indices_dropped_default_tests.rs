// codechi:test zit
use persistence_kit::{inmemory::InMemoryStorage, Storage, StorageError};
use uuid::Uuid;

#[test]
fn default_runs_the_body_unchanged() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let mut calls = 0;
    let result = storage.with_indices_dropped(&["undeclared"], &mut || {
        calls += 1;
        Ok(())
    });
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(calls, 1);

    let result = storage.with_indices_dropped(&[], &mut || {
        Err(StorageError::InvalidQuery { detail: "body failure".into() })
    });
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail }) if detail == "body failure"));
}

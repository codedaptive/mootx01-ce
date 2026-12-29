use std::sync::Arc;
use corpus_kit::InvertedIndexStore;
use persistence_kit::{inmemory::InMemoryStorage, Storage};

#[test]
fn store_identity_and_lifetime_follow_the_storage_instance() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let other_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));

    let first = InvertedIndexStore::open_for_storage(&storage).unwrap();
    let same = InvertedIndexStore::open_for_storage(&storage).unwrap();
    let readonly = InvertedIndexStore::open_readonly_for_storage(&storage).unwrap();
    let other = InvertedIndexStore::open_for_storage(&other_storage).unwrap();
    assert!(Arc::ptr_eq(&first, &same));
    assert!(Arc::ptr_eq(&first, &readonly));
    assert!(!Arc::ptr_eq(&first, &other));

    let weak = Arc::downgrade(&first);
    drop(first);
    drop(same);
    drop(readonly);
    assert!(weak.upgrade().is_none());
    let reopened = InvertedIndexStore::open_for_storage(&storage).unwrap();
    let reopened_readonly = InvertedIndexStore::open_readonly_for_storage(&storage).unwrap();
    assert!(Arc::ptr_eq(&reopened, &reopened_readonly));
}

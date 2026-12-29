// codechi:test zut
use super::subject_debt_paying_storage::PagingStorage;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::{Storage, StorageError};
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn paging_storage_forwards_open_existing() {
    let schema = SchemaDeclaration::new("forwarding", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".to_string()],
    )]);
    let inner = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    inner.open(&schema).unwrap();
    let storage = PagingStorage {
        inner,
        armed: Arc::new(AtomicBool::new(false)),
        reads: Arc::new(AtomicUsize::new(0)),
        target: String::new(),
    };
    assert_eq!(storage.open_existing(&schema), Ok(()));
    let mut wider_schema = schema.clone();
    wider_schema.tables.push(TableDeclaration::new(
        "absent", vec![ColumnDeclaration::text("id")], vec!["id".to_string()],
    ));
    assert_eq!(
        storage.open_existing(&wider_schema),
        Err(StorageError::ConstraintViolation {
            detail: "frozen schema is incomplete: absent".to_string(),
        })
    );
}

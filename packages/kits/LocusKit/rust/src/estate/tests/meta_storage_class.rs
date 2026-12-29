// codechi:test zit
use super::storage_failing_store::StorageFailingStore;
use super::support::FakeStore;
use crate::estate::Estate;
use crate::estate_types::OwnerCredentials;
use persistence_kit::StorageError;
use std::sync::Arc;

fn estate_over_failing_store() -> (Arc<StorageFailingStore>, Estate) {
    let store = Arc::new(StorageFailingStore::new(FakeStore::new(
        "v1.0",
        "55555555-5555-5555-5555-555555555555",
    )));
    let estate = Estate::create(
        store.clone(),
        OwnerCredentials::new("alice@icloud.com"),
        None,
    )
    .unwrap();
    (store, estate)
}

fn rows() -> [(&'static str, StorageError, &'static str); 2] {
    [
        (
            "backend unavailable",
            StorageError::BackendUnavailable { reason: "disk gone".to_string() },
            r#"Storage(BackendUnavailable { reason: "disk gone" })"#,
        ),
        (
            "constraint violation",
            StorageError::ConstraintViolation { detail: "dup".to_string() },
            r#"Storage(ConstraintViolation { detail: "dup" })"#,
        ),
    ]
}

#[test]
fn meta_keeps_the_storage_class() {
    let (store, estate) = estate_over_failing_store();
    for (name, error, expected) in rows() {
        store.arm_get_meta(error);
        let got = estate.meta("neuronkit.test").unwrap_err();
        assert_eq!(format!("{got:?}"), expected, "row: {name}");
    }
}

#[test]
fn unarmed_meta_fails_loud() {
    let (_, estate) = estate_over_failing_store();
    assert_eq!(
        format!("{:?}", estate.meta("neuronkit.test")),
        r#"Err(SubstrateUnavailable("DatabaseUnavailable: get_meta not implemented for this DrawerStore impl"))"#,
    );
}

#[test]
fn set_meta_keeps_the_storage_class() {
    let (store, estate) = estate_over_failing_store();
    for (name, error, expected) in rows() {
        store.arm_set_meta(error);
        let got = estate.set_meta("neuronkit.test", "v").unwrap_err();
        assert_eq!(format!("{got:?}"), expected, "row: {name}");
    }
}

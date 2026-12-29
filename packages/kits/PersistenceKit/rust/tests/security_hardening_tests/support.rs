//! Shared fixtures for the security tests: the InMemory storage, the simple and hashable schemas, a row.

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────

pub(super) fn make_storage() -> InMemoryStorage {
    InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    ))
}

pub(super) fn simple_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "SecurityHardeningTestKit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("label"),
                ColumnDeclaration::bitmap("flags"),
            ],
            vec!["id".to_string()],
        )],
    )
}

pub(super) fn open_simple_schema(storage: &dyn Storage) {
    storage.open(&simple_schema()).expect("open schema");
}

pub(super) fn open_hashable_schema(storage: &InMemoryStorage) {
    let schema = SchemaDeclaration::new(
        "HashTestKit",
        1,
        vec![TableDeclaration::new(
            "entries",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("title"),
                ColumnDeclaration::text("body").nullable(),
                ColumnDeclaration::bitmap("flags"),
                ColumnDeclaration::blob("content_hash").nullable(),
            ],
            vec!["id".to_string()],
        )
        .hashable()],
    );
    storage.open(&schema).expect("open schema");
}

pub(super) fn simple_row(id: Uuid, label: &str) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".into(), TypedValue::Uuid(id));
    m.insert("label".into(), TypedValue::Text(label.into()));
    m.insert("flags".into(), TypedValue::Bitmap(0));
    m
}

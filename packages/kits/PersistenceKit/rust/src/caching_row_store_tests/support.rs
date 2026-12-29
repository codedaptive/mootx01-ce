//! Fixtures shared by the CachingRowStore tests: the schema, storage, cache, rows and predicates.

use crate::cache_config::EstateCacheConfig;
use crate::caching_row_store::CachingRowStore;
use crate::inmemory::InMemoryStorage;
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use crate::storage::{BackendConfiguration, EstateConfiguration, Storage};
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

// ─────────────────────────────────────────────────────────────────
// Fixtures
// ─────────────────────────────────────────────────────────────────

pub(super) fn make_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CacheTest",
        1,
        vec![
            TableDeclaration::new(
                "things",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("name").nullable(),
                    ColumnDeclaration::int("provenance").nullable(),
                ],
                vec!["id".to_string()],
            ),
            TableDeclaration::new(
                "nodes",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("merkle_root").nullable(),
                ],
                vec!["id".to_string()],
            ),
        ],
    )
}

pub(super) fn make_storage() -> InMemoryStorage {
    let id = uuid::Uuid::new_v4();
    let storage = InMemoryStorage::new(EstateConfiguration::new(
        id,
        BackendConfiguration::InMemory,
    ));
    storage.open(&make_schema()).expect("schema open");
    storage
}

pub(super) fn make_caching(
    backing: Arc<dyn RowStore>,
    ceiling_bytes: i64,
    threshold: i32,
) -> Arc<CachingRowStore> {
    Arc::new(CachingRowStore::new(
        backing,
        EstateCacheConfig::new(true, ceiling_bytes, threshold),
    ))
}

/// Encode a sensitivity ordinal into the provenance bitmap column value.
/// Ordinals: 0=Normal, 1=Elevated, 2=Restricted, 3=Secret, matching the
/// `Sensitivity` cases in LocusKit. Sensitivity lives in bits 30–35 of the
/// provenance bitmap (scale-gapped: Normal=0, Elevated=16, Restricted=32, Secret=48).
pub(super) fn provenance(level: i64) -> TypedValue {
    TypedValue::Int((level * 16) << 30)  // ordinal → scale-gapped raw at bits 30–35
}

pub(super) fn id_predicate(id: uuid::Uuid) -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("things", "id"),
        TypedValue::Uuid(id),
    )
}

pub(super) fn row(id: uuid::Uuid, name: &str) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Uuid(id));
    m.insert("name".to_string(), TypedValue::Text(name.to_string()));
    m
}

pub(super) fn row_with_provenance(id: uuid::Uuid, name: &str, level: i64) -> BTreeMap<String, TypedValue> {
    let mut m = row(id, name);
    m.insert("provenance".to_string(), provenance(level));
    m
}

pub(super) fn node_id_predicate(id: uuid::Uuid) -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("nodes", "id"),
        TypedValue::Uuid(id),
    )
}

pub(super) fn node_row(id: uuid::Uuid, merkle_root: &str) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Uuid(id));
    m.insert("merkle_root".to_string(), TypedValue::Text(merkle_root.to_string()));
    m
}

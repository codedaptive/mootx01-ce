//! Shared setup for the grant wire-form hop tests: the vectors, a scratch estate and grant builders.
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};
use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    CustodyMode, Grant, GrantLifetime, GrantScope, GrantStore, ReSharePermission,
};
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};
use serde_json::Value;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_790_300_000_000;

pub(super) fn vectors() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance/grant_wire_form_vectors.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("vectors readable")).expect("vectors are JSON")
}

pub(super) fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_else(|| panic!("vector field {key} is a string: {v}"))
}

pub(super) struct TempDb(PathBuf);
impl TempDb {
    fn new() -> Self { Self(std::env::temp_dir().join(format!("grant-wire-form-migration-{}.sqlite", Uuid::new_v4()))) }
    pub(super) fn storage(&self) -> Arc<dyn Storage> {
        Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: self.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap())
    }
}
impl Drop for TempDb {
    fn drop(&mut self) { for suffix in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display())); } }
}

/// A format-`stamp` estate with an empty grants table.
pub(super) fn estate(stamp: EstateFormatVersion) -> (TempDb, Arc<dyn Storage>) {
    let db = TempDb::new();
    let storage = db.storage();
    GrantStore::new(Arc::clone(&storage)).unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(stamp, NOW).unwrap();
    (db, storage)
}

fn id_predicate(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("grants", "id"), TypedValue::Text(id.to_string()))
}

/// Overwrite a stored grant's JSON columns with the given texts, as a pre-1.17
/// writer left them.
pub(super) fn set_columns(storage: &dyn Storage, id: Uuid, scope: &str, lifetime: &str) {
    let values = BTreeMap::from([
        ("scope_json".to_string(), TypedValue::Text(scope.into())),
        ("lifetime_json".to_string(), TypedValue::Text(lifetime.into())),
    ]);
    assert_eq!(storage.row_store().update("grants", values, &id_predicate(id)).unwrap(), 1);
}

pub(super) fn columns(storage: &dyn Storage, id: Uuid) -> (String, String) {
    let row = storage.row_store().query("grants", Some(&id_predicate(id)), &[], Some(1), None).unwrap().remove(0).values;
    let text = |c: &str| match row.get(c) { Some(TypedValue::Text(t)) => t.clone(), other => panic!("{c}: {other:?}") };
    (text("scope_json"), text("lifetime_json"))
}

pub(super) fn grant(scope: GrantScope, lifetime: GrantLifetime, issued_at: f64) -> Grant {
    Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: Uuid::new_v4(),
        scope,
        content_level: 2,
        lifetime,
        custody_mode: CustodyMode::HandedOver,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 1.0,
        issued_at,
        signature: Vec::new(),
    }
}

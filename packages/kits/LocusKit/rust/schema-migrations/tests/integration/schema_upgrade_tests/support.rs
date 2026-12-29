use persistence_kit::predicate::StoragePredicate;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::schema::TableDeclaration;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::BackendConfiguration;
use persistence_kit::storage::EstateConfiguration;
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use std::collections::BTreeMap;
use std::sync::Arc;
use crate::scratch::ScratchDir;
use uuid::Uuid;

pub(super) struct TempDb {
    pub(super) path: String,
    _scratch: ScratchDir,
}

impl TempDb {
    pub(super) fn new() -> Self {
        let scratch = ScratchDir::new("schema-upgrade");
        let path = scratch.file("schema_upgrade.db");
        TempDb { path, _scratch: scratch }
    }
}

pub(super) fn open(path: &str) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("sqlite storage"))
}

pub(super) fn table(name: &str, columns: Vec<ColumnDeclaration>, pk: &[&str]) -> TableDeclaration {
    TableDeclaration {
        name: name.to_string(),
        columns,
        primary_key: pk.iter().map(|s| s.to_string()).collect(),
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}

pub(super) fn columns_exist(storage: &Arc<dyn Storage>, table: &str, columns: &[&str]) -> bool {
    let values: BTreeMap<String, TypedValue> = columns
        .iter()
        .map(|c| (c.to_string(), TypedValue::Null))
        .collect();
    storage
        .row_store()
        .update(table, values, &StoragePredicate::IsFalse)
        .is_ok()
}
pub(super) use super::schema_19::schema_19;

use crate::migrate_admitted::migrate_admitted;
use crate::CorpusSchemaUpgradeError;
use corpus_kit::{BundleStore, CorpusKitError, CorpusKitResult};
use corpus_kit::schema_upgrade_seam::store_unavailable;
use persistence_kit::{
    with_transaction, Column, IsolationLevel, Migration, OrderClause, OrderDirection, SchemaDeclaration,
    SchemaOperation, Storage, StorageError, StoragePredicate, StorageRow, StorageTransaction, TypedValue,
};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::collections::BTreeMap;

const STEP: &str = "corpus migrate CorpusKit";

pub(crate) fn migrate_corpus_bundle(
    storage: &dyn Storage,
    declaration: &SchemaDeclaration,
    version: i32,
    admission: &SchemaUpgradeAdmission,
    now: i64,
) -> Result<(), CorpusSchemaUpgradeError> {
    if version != 3 || !storage.table_exists("chunks").map_err(|e| store_unavailable(STEP, e))? {
        return migrate_admitted(storage, declaration, admission, STEP);
    }
    let mut declaration = declaration.clone();
    let mut operations: Vec<_> = declaration.tables.iter()
        .filter(|table| table.name == "chunks")
        .flat_map(|table| &table.columns)
        .filter(|column| matches!(column.name.as_str(), "physical_time" | "logical_count" | "node_id"))
        .map(|column| SchemaOperation::AddColumn {
            table: "chunks".into(),
            column: column.clone().with_default(TypedValue::Int(0)),
        }).collect();
    operations.push(SchemaOperation::RebuildTable { name: "chunks".into() });
    for index in declaration.indices.iter().filter(|index| index.name == "idx_chunks_hlc") {
        operations.push(SchemaOperation::DropIndex { name: index.name.clone() });
        operations.push(SchemaOperation::AddIndex(index.clone()));
    }
    declaration.migrations.push(Migration { from_version: 3, to_version: 5, operations });
    with_transaction(
        storage,
        IsolationLevel::Serializable,
        |txn| {
            migrate_admitted(storage, &declaration, admission, STEP)?;
            Ok(fill(txn, now)?)
        },
        |e| store_unavailable(STEP, e).into(),
    )
}

fn fill(txn: &dyn StorageTransaction, now: i64) -> CorpusKitResult<()> {
    let failed = |error| store_unavailable(STEP, error);
    const PAGE_SIZE: usize = 512;
    let store = txn.row_store();
    let order = [OrderClause::new(Column::new("chunks", "id"), OrderDirection::Ascending)];
    let mut offset = 0;
    loop {
        let rows = store.query_projected(
            "chunks", &["id", "hlc", "created_at"], None, &order, Some(PAGE_SIZE), Some(offset),
        ).map_err(failed)?;
        for row in &rows {
            let id = cell(row, "id", "expected a UUID", |value| match value {
                TypedValue::Uuid(id) => Some(*id),
                _ => None,
            }).map_err(failed)?;
            let packed = cell(row, "hlc", "expected a packed HLC", |value| match value {
                TypedValue::Hlc(hlc) => Some(hlc.packed()),
                _ => None,
            }).map_err(failed)?;
            let created = cell(row, "created_at", "expected a timestamp", |value| match value {
                TypedValue::Timestamp(ms) => Some(*ms),
                _ => None,
            }).map_err(failed)?;
            let stamp = BundleStore::derive_chunk_hlc(packed, created, now);
            let values = BTreeMap::from([
                ("physical_time".into(), TypedValue::Int(stamp.physical_time)),
                ("logical_count".into(), TypedValue::Int(i64::from(stamp.logical_count))),
                ("node_id".into(), TypedValue::Int(i64::from(stamp.node_id))),
            ]);
            let predicate = StoragePredicate::Eq(Column::new("chunks", "id"), TypedValue::Uuid(id));
            let affected = store.update("chunks", values, &predicate).map_err(failed)?;
            if affected != 1 {
                return Err(CorpusKitError::StoreUnavailable(format!(
                    "{STEP}: chunk {id}: the stamp update changed {affected} rows, expected 1"
                )));
            }
        }
        if rows.len() < PAGE_SIZE {
            return Ok(());
        }
        offset += rows.len();
    }
}

fn cell<T>(row: &StorageRow, column: &str, expected: &str, read: impl FnOnce(&TypedValue) -> Option<T>) -> Result<T, StorageError> {
    let value = row.get(column);
    value.and_then(read).ok_or_else(|| StorageError::CorruptStoredValue {
        table: "chunks".into(),
        column: column.into(),
        stored_text: expected.into(),
    })
}

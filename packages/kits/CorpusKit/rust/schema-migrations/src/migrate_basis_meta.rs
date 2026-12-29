use crate::migrate_admitted::migrate_admitted;
use crate::CorpusSchemaUpgradeError;
use corpus_kit::schema_upgrade_seam::store_unavailable;
use persistence_kit::{
    with_transaction, Column, IsolationLevel, RowStore, SchemaDeclaration, Storage, StoragePredicate,
    StorageResult, TypedValue,
};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

pub(crate) fn migrate_basis_meta(
    storage: &dyn Storage,
    declaration: &SchemaDeclaration,
    admission: &SchemaUpgradeAdmission,
    step: &str,
) -> Result<(), CorpusSchemaUpgradeError> {
    with_transaction(
        storage,
        IsolationLevel::Serializable,
        |txn| {
            migrate_admitted(storage, declaration, admission, step)?;
            Ok(fill(txn.row_store().as_ref()).map_err(|e| store_unavailable(step, e))?)
        },
        |e| store_unavailable(step, e).into(),
    )
}

fn fill(rows: &dyn RowStore) -> StorageResult<()> {
    let first_parts = rows.query_projected(
        "corpus_provider_basis",
        &["model_id", "model_version", "trained_at", "trained_chunk_count"],
        Some(&StoragePredicate::Eq(Column::new("corpus_provider_basis", "part_index"), TypedValue::Int(0))),
        &[],
        None,
        None,
    )?;
    for part in first_parts {
        rows.upsert(
            "corpus_provider_basis_meta",
            part.values,
            &["model_id".to_string(), "model_version".to_string()],
        )?;
    }
    Ok(())
}

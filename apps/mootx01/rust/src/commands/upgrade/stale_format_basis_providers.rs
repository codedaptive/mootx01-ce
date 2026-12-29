use super::*;

/// Provider keys (`model_id@model_version`) whose part-0 basis row carries a
/// frame version other than `BASIS_FORMAT_VERSION`, sorted. Empty when the
/// table is absent (an estate that never held a trained basis) or every row
/// is current. Opens the estate SQLite directly (no schema ladder); the
/// sibling `db.key` is adopted automatically for encrypted estates.
pub(super) fn stale_format_basis_providers(estate: &std::path::Path) -> Result<Vec<String>, StepCause> {
    use corpus_kit_providers::BASIS_FORMAT_VERSION;
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use persistence_kit::types::{Column, TypedValue};
    use uuid::Uuid;

    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: estate.display().to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).map_err(StepCause::owner_display)?;
    let predicate = StoragePredicate::Eq(
        Column::new("corpus_provider_basis", "part_index"),
        TypedValue::Int(0),
    );
    // Absence is successful no-work; a failed read of an existing table is
    // not evidence of absence and must keep the estate hook closed.
    if storage.row_store().count("sqlite_master", Some(&StoragePredicate::Eq(
        Column::new("sqlite_master", "name"), TypedValue::Text("corpus_provider_basis".into()),
    ))).map_err(StepCause::owner_display)? == 0 {
        return Ok(Vec::new());
    }
    let rows = storage.row_store()
        .query("corpus_provider_basis", Some(&predicate), &[], None, None)
        .map_err(StepCause::owner_display)?;
    let mut stale = Vec::new();
    for row in &rows {
        let (Some(TypedValue::Text(model_id)), Some(TypedValue::Text(model_version)), Some(TypedValue::Blob(basis))) =
            (row.get("model_id"), row.get("model_version"), row.get("basis"))
        else {
            continue;
        };
        if corpus_kit::basis_blob_frame::format_version(basis) != Some(BASIS_FORMAT_VERSION) {
            stale.push(format!("{model_id}@{model_version}"));
        }
    }
    stale.sort();
    Ok(stale)
}

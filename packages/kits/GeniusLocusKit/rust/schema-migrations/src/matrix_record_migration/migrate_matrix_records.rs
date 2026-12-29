// The 1.9 -> 1.10 matrix-records upgrade.

use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    matrix::{MatrixRecordError, MatrixRecordStore, MatrixRefreshLimits, MatrixRefreshWorker},
};
use persistence_kit::*;
use crate::migrate_unrecorded_schema::migrate_unrecorded_schema;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use std::sync::{atomic::AtomicBool, Arc};

use super::failure::failure;
use super::{decode_legacy_calibration, legacy_matrix_schema, retired_matrix_schema, MatrixRecordMigrationError};

pub fn migrate_matrix_records(
    storage: Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    id: &str,
    now_millis: i64,
    requested_limits: MatrixRefreshLimits,
) -> Result<bool, MatrixRecordMigrationError> {
    require_schema_upgrade_admission(admission)?;
    rebuild_matrix_records(storage, admission, id, now_millis, requested_limits)
}

fn rebuild_matrix_records(
    storage: Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    id: &str,
    now_millis: i64,
    requested_limits: MatrixRefreshLimits,
) -> Result<bool, MatrixRecordMigrationError> {
    let audit_row_count = storage.audit_log().count()?;
    let source_row_count = storage.row_store().count("drawers", None)?;
    let limits = MatrixRefreshLimits {
        audit_events: requested_limits.audit_events.max(audit_row_count),
        cells: requested_limits
            .cells
            .max((audit_row_count + source_row_count).saturating_mul(8)),
        source_rows: requested_limits.source_rows.max(source_row_count),
    };
    let format = EstateFormatStore::new(storage.clone());
    let found = format
        .read_if_present()
        .map_err(backend_failure)?;
    if found.is_some_and(|f| f > EstateFormatVersion::V1_10) {
        return Err(failure("newer estate format").into());
    }
    if found == Some(EstateFormatVersion::V1_10) {
        return Ok(false);
    }
    let mut did_migrate = false;
    let store = MatrixRecordStore::new(storage.clone());
    store.prepare()?;
    let mut phase = store
        .state(id)?
        .and_then(|r| match r.get("migration_phase") {
            Some(TypedValue::Text(p)) => Some(p.clone()),
            _ => None,
        });
    if (phase.as_deref() != Some("reclaimPending") && phase.as_deref() != Some("complete"))
        || store.active_generation(id)?.is_none()
    {
        if storage.current_schema_version_for("GeniusLocusKitMatrix")? < 2 {
            let legacy = legacy_matrix_schema();
            migrate_unrecorded_schema(storage.as_ref(), &legacy, legacy.version, admission)
                .map_err(|error| match error {
                    SchemaMigrationError::NotAdmitted(error) => MatrixRecordMigrationError::NotAdmitted(error),
                    SchemaMigrationError::Storage(error) => MatrixRecordMigrationError::Storage(error),
                })?;
            let rows = storage
                .row_store()
                .query("matrix_snapshot", None, &[], Some(2), None)?;
            if rows.len() > 1 {
                return Err(failure("legacy matrix table contains multiple estates").into());
            }
            if let Some(row) = rows.first() {
                if !matches!(row.get("estate_id"),Some(TypedValue::Text(owner)) if owner.eq_ignore_ascii_case(id))
                {
                    return Err(failure("legacy matrix ownership or payload is invalid").into());
                }
                let bytes = match row.get("snapshot") {
                    Some(TypedValue::Blob(b)) => b,
                    _ => return Err(failure("legacy matrix ownership or payload is invalid").into()),
                };
                let calibration = decode_legacy_calibration(bytes)?;
                for model in calibration.curves.keys() {
                    store.save_calibration(id, &calibration, model)?;
                }
                if store.load_calibration(id)? != calibration {
                    return Err(failure("calibration verification failed; legacy snapshot retained").into());
                }
                did_migrate = true;
            }
            store.set_migration(id, "rebuilding", 0)?;
            persistence_kit_schema_migrations::migrate_schema(&*storage, &retired_matrix_schema(), admission)
                .map_err(|error| match error {
                    SchemaMigrationError::NotAdmitted(error) => MatrixRecordMigrationError::NotAdmitted(error),
                    SchemaMigrationError::Storage(error) => MatrixRecordMigrationError::Storage(error),
                })?;
        }
        store.invalidate(id)?;
        let worker = MatrixRefreshWorker::new(storage.clone(), id.into(), None, false);
        let result = worker
            .request(now_millis, limits, false)
            .and_then(|(_, ticket)| {
                ticket
                    .wait()?
                    .ok_or_else(|| failure("rebuild produced no result"))
            });
        worker.close();
        let rebuilt = result?;
        if store.load(id, limits.cells)?.as_ref() != Some(rebuilt.as_ref()) {
            return Err(failure("rebuilt matrix verification failed").into());
        }
        let active = store.active_generation(id)?.into_iter().collect();
        store.prune(id, &active, &AtomicBool::new(false))?;
        store.set_migration(id, "reclaimPending", 0)?;
        phase = Some("reclaimPending".into());
    }
    if phase.as_deref() != Some("complete") {
        let report = storage.perform_maintenance(None, None).map_err(backend_failure)?;
        if report.backend == "unsupported" || (report.backend == "sqlite" && !report.performed) {
            return Err(MatrixRecordError::MaintenanceUnavailable.into());
        }
        store.set_migration(id, "complete", report.reclaimed_bytes)?;
    }
    format
        .stamp(EstateFormatVersion::V1_10, now_millis)
        .map_err(backend_failure)?;
    Ok(did_migrate)
}

fn backend_failure(error: impl ToString) -> StorageError {
    StorageError::BackendError {
        underlying: format!("matrix migration: {}", error.to_string()),
    }
}

use crate::VacuumPendingError;
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration, TypedValue};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(crate) const TABLE: &str = "glk_upgrade_pending";

pub(crate) fn declaration() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "GLKUpgradePending",
        1,
        vec![TableDeclaration::new(
            TABLE,
            vec![ColumnDeclaration::text("step"), ColumnDeclaration::text("marked_at")],
            vec!["step".into()],
        )],
    )
}

pub fn mark_vacuum_pending(
    storage: &Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    step: &str,
    now_millis: i64,
) -> Result<(), VacuumPendingError> {
    require_schema_upgrade_admission(admission).map_err(VacuumPendingError::NotAdmitted)?;
    record_pending(storage, admission, step, now_millis)
}

pub(crate) fn record_pending(
    storage: &Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    step: &str,
    now_millis: i64,
) -> Result<(), VacuumPendingError> {
    persistence_kit_schema_migrations::migrate_schema(storage.as_ref(), &declaration(), admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => VacuumPendingError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => VacuumPendingError::Storage(error),
        })?;
    let stamp = persistence_kit::timestamp::format_iso8601_whole_seconds(now_millis);
    storage.row_store().upsert(
        TABLE,
        BTreeMap::from([
            ("step".into(), TypedValue::Text(step.into())),
            ("marked_at".into(), TypedValue::Text(stamp)),
        ]),
        &["step".into()],
    )?;
    Ok(())
}

use super::*;

pub(super) fn import_into_other_registered_estates(
    record: &EstateRecord,
    table: &genius_locus_kit::estate_preference_table::EstatePreferenceTable,
    records: Option<&[EstateRecord]>,
    settings_dir: &std::path::Path,
    admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission,
    now_ms: i64,
) -> Result<Vec<String>, StepCause> {
    use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
    if record.kind != EstateRecordKind::Registered { return Ok(Vec::new()); }
    let moved = genius_locus_kit_migrations::moved_values(settings_dir, table, Some(admission))
        .map_err(StepCause::owner_display)?;
    if moved.is_empty() { return Ok(Vec::new()); }
    let Some(records) = records else { return Ok(vec!["(catalog unreadable)".into()]) };
    let mut waiting = Vec::new();
    for other in records.iter().filter(|other| other.kind == EstateRecordKind::Registered && other.name != record.name) {
        match preference_storage(other)? {
            Some(storage) => {
                genius_locus_kit_migrations::import_into(
                    &EstatePreferenceTable::new(storage), Some(admission), &moved, now_ms,
                ).map_err(|error| match error {
                    genius_locus_kit_migrations::PreferenceTableMigrationError::MigrationRequired { cause } =>
                        StepCause::Refused(StepRefusal::EstateNeedsUpgrade {
                            name: other.name.clone(), cause: cause.to_string(),
                        }),
                    other_error => StepCause::owner_display(other_error),
                })?;
            }
            None => waiting.push(other.name.clone()),
        }
    }
    Ok(waiting)
}

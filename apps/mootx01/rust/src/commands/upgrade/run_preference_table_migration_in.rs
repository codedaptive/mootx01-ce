use super::*;

pub(super) fn run_preference_table_migration_in(
    record: &EstateRecord,
    admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission,
    now_ms: i64,
    settings_dir: &std::path::Path,
    records: &dyn Fn() -> Result<Option<Vec<EstateRecord>>, StepCause>,
) -> StepResult {
    use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
    if record.backend == genius_locus_kit::EstateBackend::Sqlite && !record.database_path().exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(&record.pid_path(), "preference table migration", &PlatformDaemon, || {
        let storage = match preference_storage(record) {
            Ok(Some(storage)) => storage,
            Ok(None) => return Ok(()),
            Err(error) => {
                println!("  ✗ preference table migration failed — the estate does not open: {error}");
                return Err(error);
            }
        };
        let table = EstatePreferenceTable::new(std::sync::Arc::clone(&storage));
        let mut waiting: Vec<String> = Vec::new();
        let mut import_failure = None;
        if record.backend == genius_locus_kit::EstateBackend::Sqlite {
            if let Err(error) = open_manifest_rows(storage.as_ref()) {
                println!("  ✗ preference table migration failed — the estate does not open: {error}");
                return Err(error);
            }
            match genius_locus_kit_migrations::manifest_preference_fold::run(
                storage.as_ref(), Some(admission), &table, now_ms) {
                Ok(folded) => println!("{}", manifest_fold_line(&folded)),
                Err(error) => {
                    println!("  ✗ preference table migration failed: {error}\n    config.json is unchanged. Run `mootx01 upgrade` to retry.");
                    return Err(StepCause::owner_display(error));
                }
            }
        } else {
            println!("  · preference table: a PostgreSQL estate's manifest settings are not moved (forward-only)");
        }
        let result = genius_locus_kit_migrations::preference_table_migration::run(
            settings_dir, &table, Some(admission), now_ms,
            &mut || {
                if record.kind != EstateRecordKind::Registered { return true; }
                match records().and_then(|records| import_into_other_registered_estates(record, &table, records.as_deref(), settings_dir, admission, now_ms)) {
                    Ok(names) => { waiting = names; waiting.is_empty() }
                    Err(error) => { import_failure = Some(error); false }
                }
            });
        if let Some(error) = import_failure {
            if let StepCause::Refused(refusal @ StepRefusal::EstateNeedsUpgrade { .. }) = &error {
                println!("mootx01 upgrade: {refusal}");
            }
            return Err(error);
        }
        match result {
            Ok(report) if report.found.is_empty() => {
                println!("  ✓ preference table: nothing to move from config.json");
                Ok(())
            }
            Ok(report) => {
                let names: Vec<&str> = report.found.iter().map(|row| row.as_str()).collect();
                println!("  ✓ preference table: {} of {} moved preference(s) copied ({})",
                    report.copied.len(), report.found.len(), names.join(", "));
                if report.removed_from_settings {
                    println!("  ✓ preference table: the moved keys are removed from config.json");
                } else {
                    println!("  · preference table: config.json keeps the moved keys until these registered estates are upgraded: {}",
                        waiting.join(", "));
                }
                Ok(())
            }
            Err(error) => {
                println!("  ✗ preference table migration failed: {error}\n    config.json is unchanged. Run `mootx01 upgrade` to retry.");
                Err(StepCause::owner_display(error))
            }
        }
    }) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}

fn open_manifest_rows(storage: &dyn persistence_kit::Storage) -> StepResult {
    if locus_kit::manifest_rows::exists(storage).map_err(StepCause::owner_display)? {
        open_locus_kit_current(storage, true)?;
    }
    Ok(())
}

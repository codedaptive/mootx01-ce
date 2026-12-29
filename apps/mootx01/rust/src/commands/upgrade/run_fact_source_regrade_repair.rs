use super::*;

pub(super) fn run_fact_source_regrade_repair(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    if record.backend != genius_locus_kit::EstateBackend::Sqlite {
        println!("  · fact source re-grade repair: skipped on PostgreSQL (forward-only; new re-grades apply the floor and contest accepted facts)");
        return Ok(());
    }
    if !record.database_path().exists() { return Ok(()); }
    with_resident_daemon_quiesced(&record.pid_path(), "fact source re-grade repair", &PlatformDaemon, || {
        match preference_storage(record)? {
            Some(storage) => fact_source_regrade_repair_in(storage.as_ref(), admission, now_ms)
                .map_err(StepCause::owner_display),
            None => Ok(()),
        }
    }).unwrap_or(Err(StepCause::Refused(StepRefusal::Quiesce)))
}

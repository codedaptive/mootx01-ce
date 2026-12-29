use super::*;

pub(super) fn run_recall_time_convergence(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use uuid::Uuid;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "recall time convergence",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<genius_locus_kit_migrations::RecallTimeConvergenceReport, StepCause> {
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                drop(reg);
                let raw: std::sync::Arc<dyn Storage> = std::sync::Arc::new(SqliteStorage::new(EstateConfiguration::new(
                    Uuid::new_v4(),
                    BackendConfiguration::Sqlite { path: estate.display().to_string(), busy_timeout_secs: 5.0 },
                )).map_err(StepCause::owner_display)?);
                let report = genius_locus_kit_migrations::converge_recall_trace_times(std::sync::Arc::clone(&raw), Some(admission))
                    .map_err(StepCause::owner_debug);
                let closed = raw.close().map_err(StepCause::owner_display);
                report.and_then(|report| closed.map(|()| report))
            })();
            match result {
                Ok(report) => {
                    println!("  ✓ recall times: {} rewritten to milliseconds, {} unreadable left unchanged (of {} recall traces)",
                        report.rewritten, report.unreadable, report.examined);
                    Ok(())
                }
                Err(e) => {
                    println!("  ✗ recall time convergence failed: {e}\n    Rows already rewritten keep the millisecond form. Run `mootx01 upgrade` to retry.");
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}

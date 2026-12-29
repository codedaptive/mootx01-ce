use super::*;

pub(super) fn run_matrix_records_upgrade(
    record: &EstateRecord,
    admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission,
    now_ms: i64,
) -> StepResult {
    let estate = record.database_path();
    if !estate.exists() { return Ok(()); }
    with_resident_daemon_quiesced(&record.pid_path(), "matrix storage upgrade", &PlatformDaemon, || {
        let unreadable_grants = match matrix_records_upgrade_in(&estate, admission, now_ms) {
            Ok(ids) => ids,
            Err(cause) => {
                println!("  ✗ matrix storage upgrade failed: {cause}; serving remains gated until upgrade succeeds");
                return Err(cause);
            }
        };
        println!("  ✓ matrix records prepared; required retirement and reclamation complete");
        for line in grant_reissue_lines(&unreadable_grants) { println!("{line}"); }
        Ok(())
    }).unwrap_or(Err(StepCause::Refused(StepRefusal::Quiesce)))
}

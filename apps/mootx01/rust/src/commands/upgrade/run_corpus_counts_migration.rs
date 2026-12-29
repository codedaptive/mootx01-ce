use super::*;

/// Quiesce and report the corpus-counts migration using the command's epoch-millisecond `now_ms`.
pub(super) fn run_corpus_counts_migration(
    record: &EstateRecord,
    admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission,
    now_ms: i64,
) -> StepResult {
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
    use uuid::Uuid;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }

    let Some(result) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "corpus-counts migration",
        &PlatformDaemon,
        || {
        let estate_config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: estate.display().to_string(),
                busy_timeout_secs: 5.0,
            },
        );

        corpus_counts_migration_core(&estate_config, admission, now_ms)
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };

    match result {
        Ok((vocab_deleted, counts_updated)) => {
            if vocab_deleted == 0 && counts_updated == 0 {
                println!("  ✓ corpus-counts migration: nothing to clear");
            } else {
                println!(
                    "  ✓ corpus-counts migration: {} vocab rows cleared, {} counts blobs zeroed",
                    vocab_deleted, counts_updated
                );
            }
        }
        Err(e) => {
            println!(
                "  ✗ corpus-counts migration failed: {e}\n    \
                 The estate is readable in its current shape. Run `mootx01 upgrade` to retry."
            );
            return Err(e);
        }
    }
    Ok(())
}

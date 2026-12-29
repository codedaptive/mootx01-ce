use super::*;

pub(super) fn run_shared_content_reclaim_if_pending(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    use genius_locus_kit::EstateCoordinator;
    use genius_locus_kit_migrations::{SharedContentMigrationExt, SharedContentMigrationStore};
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;
    use persistence_kit::Storage;
    use std::sync::Arc;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }

    let Some(result) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "shared-content reclaim",
        &PlatformDaemon,
        || {
        (|| -> Result<Option<persistence_kit::maintenance::MaintenanceReport>, StepCause> {
            let sqlite_store = SqliteDrawerStore::from_path(
                &estate.display().to_string(),
                now_ms,
                None,
                5.0,
            )
            .map_err(StepCause::owner_display)?;
            let store: Arc<dyn DrawerStore> = Arc::new(sqlite_store);
            let storage: Arc<dyn Storage> = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
            storage
                .migrate(&SharedContentMigrationStore::schema_declaration())
                .map_err(|e| StepCause::owner_debug(e).context("ledger schema apply"))?;
            let mut coord = EstateCoordinator::new();
            let handle = coord
                .open(store, OwnerCredentials::new("mootx01-upgrade"), 0, 100)
                .map_err(StepCause::owner_debug)?;
            let report = coord
                .complete_shared_content_reclaim(&handle, Some(admission), now_ms)
                .map_err(StepCause::owner_debug)?;
            Ok(report)
        })()
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };

    match result {
        Ok(Some(report)) => {
            if report.reclaimed_bytes > 0 {
                println!(
                    "  ✓ shared-content reclaim: {} bytes returned to filesystem",
                    report.reclaimed_bytes
                );
            } else {
                println!(
                    "  ✓ shared-content reclaim: complete (maintenance ran, no pages to reclaim)"
                );
            }
            Ok(())
        }
        Ok(None) => {
            println!("  ✓ shared-content reclaim: not pending");
            Ok(())
        }
        Err(e) => {
            println!(
                "  ✗ shared-content reclaim failed: {e}\n    \
                 If the inventory trim committed before this failure, freed pages remain\n    \
                 on the freelist until a VACUUM completes. Run `mootx01 upgrade` to retry."
            );
            Err(e)
        }
    }
}

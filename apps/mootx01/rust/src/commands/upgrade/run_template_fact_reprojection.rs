use super::*;

pub(super) fn run_template_fact_reprojection(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let library = match installed_template_library(record) {
        Ok(Some(library)) => library,
        Ok(None) => {
            println!("  ✓ template facts: no selector package configured; stored facts unchanged");
            return Ok(());
        }
        Err(e) => {
            println!("  ✗ template fact re-projection failed — the selector package's template library is refused: {e}");
            return Err(e);
        }
    };
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "template fact re-projection",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<genius_locus_kit_migrations::TemplateFactReprojectionReport, StepCause> {
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                drop(reg);
                let store = SqliteDrawerStore::from_path(&estate.display().to_string(), now_ms, None, 5.0)
                    .map_err(StepCause::owner_display)?;
                let storage = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
                genius_locus_kit_migrations::reproject_template_facts(storage, Some(admission), &library).map_err(StepCause::owner_debug)
            })();
            match result {
                Ok(report) => {
                    println!("  ✓ template facts: {} re-projected ({} converted from v3 fields), {} already current, \
                              {} with a template the library lacks, {} unprojectable, {} without a fact row, \
                              {} awaiting acceptance (of {})",
                        report.rewritten, report.converted, report.unchanged, report.missing_template, report.unprojectable,
                        report.missing_fact, report.awaiting_acceptance, report.examined);
                    Ok(())
                }
                Err(e) => {
                    println!("  ✗ template fact re-projection failed: {e}\n    Facts already re-projected keep their new triple. Run `mootx01 upgrade` to retry.");
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}

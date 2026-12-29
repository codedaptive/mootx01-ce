use super::*;

/// Populate `kg_facts.searchProjection` and
/// `kg_facts.searchProjectionVersion` for rows that the v19 → v20
/// migration added those columns to. A fact with an empty
/// `searchProjection` is invisible to any consumer that filters on the
/// projection (the contract: a row must carry a non-empty, current-version
/// projection to participate in fact-search results). `mootx01 upgrade`
/// is the ONLY migration vehicle — no detection or
/// prompting lives anywhere else.
///
/// Idempotent: rows whose searchProjectionVersion already matches are
/// skipped. A second run over a fully-projected estate reports scanned: 0.
/// Returns successful no-work or completion, otherwise the failure as a
/// `StepCause`: an owner's cause as returned, or a CLI refusal (the quiesce among them).
pub(super) fn run_search_projection_backfill(record: &EstateRecord) -> StepResult {
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use persistence_kit::sqlite::SqliteStorage;
    use uuid::Uuid;

    let estate = record.database_path();
    // Absent estate means first run — serve creates new estates at the current version;
    // there is nothing to backfill.
    if !estate.exists() {
        return Ok(());
    }

    // Single-writer discipline: the resident daemon is stopped around the
    // work only when this is its estate.
    let Some(result) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "kg_facts search-projection backfill",
        &PlatformDaemon,
        || {
        (|| -> Result<locus_kit::kg_fact_search_projection_backfill::KGFactSearchProjectionBackfillReport, StepCause> {
            let config = EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite {
                    path: estate.display().to_string(),
                    busy_timeout_secs: 5.0,
                },
            );
            let storage = SqliteStorage::new(config).map_err(StepCause::owner_display)?;
            // The build function and version are injected via the GeniusLocusKit
            // gateway because locus-kit sits below fact-extraction-kit and must
            // not depend on it.
            let report = genius_locus_kit::kg_fact_search_projection_backfill_gateway::run(&storage)
                .map_err(StepCause::owner_display)?;
            storage.close().map_err(StepCause::owner_display)?;
            Ok(report)
        })()
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };

    match result {
        Ok(report) => {
            if report.scanned == 0 {
                println!("  ✓ kg_facts search-projection: nothing to backfill");
            } else {
                println!(
                    "  ✓ kg_facts search-projection backfill: {} scanned",
                    report.scanned
                );
            }
        }
        Err(e) => {
            println!(
                "  ✗ kg_facts search-projection backfill failed: {e}\n    Every row remains findable in its current shape. Run `mootx01 upgrade` to retry."
            );
            return Err(e);
        }
    }
    Ok(())
}

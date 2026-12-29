//! `import_json_seed`: import a schema-v1 seed file.
use genius_locus_kit::EncodeSpeed;
use vault_kit::json_import_bridge::JsonImportBridge;

use crate::estate_registry::OpenEstate;

use super::json_import_failure::JsonImportFailure;
use super::json_import_receipt::JsonImportReceipt;
use super::run_reindex_responsive::run_reindex_responsive;
use super::spawn_fact_vector_pass::spawn_fact_vector_pass;

/// Import a schema-v1 seed file through the typed bridge. The result carries
/// the exact source receipt, including subject accounting and minted drawer IDs.
pub fn import_json_seed(
    open: &OpenEstate,
    seed_path: &std::path::Path,
    wing: Option<&str>,
    mode: EncodeSpeed,
    now: i64,
) -> Result<JsonImportReceipt, JsonImportFailure> {
    let mut bridge = JsonImportBridge::new(std::sync::Arc::clone(&open.coord));
    let report = bridge.import_seed(
        seed_path,
        &open.handle,
        wing,
        now,
        Some(&|processed, total| eprintln!("json import: {processed}/{total} drawers")),
        mode,
    ).map_err(|error| match error {
        vault_kit::VaultKitError::AdapterError(message) => JsonImportFailure::Adapter(message),
        vault_kit::VaultKitError::SeedFileInvalid(message) => JsonImportFailure::InvalidSeed(message),
        error => JsonImportFailure::Failed(format!("json import failed: {error}")),
    })?;
    drop(bridge);

    if report.enqueued_for_encode
        >= genius_locus_kit::coordinator::EstateCoordinator::reindex_max_jobs_cap()
    {
        let bg_coord = std::sync::Arc::clone(&open.coord);
        let bg_handle = open.handle;
        let span = bg_coord.lock().unwrap().open_derived_rebuild_span(&bg_handle);
        let span_coord = std::sync::Arc::clone(&bg_coord);
        let spawned = std::thread::Builder::new()
            .name("json-import-reindex".into())
            .spawn(move || {
                let corpus = bg_coord.lock().ok().and_then(|c| c.corpus_handle(&bg_handle));
                if let Some(corpus) = corpus {
                    loop {
                        match corpus.ingest_queue_depth() {
                            Ok((0, 0)) => break,
                            Ok(_) => std::thread::sleep(std::time::Duration::from_millis(200)),
                            Err(_) => break,
                        }
                    }
                }
                match run_reindex_responsive(&bg_coord, &bg_handle, now, false, None) {
                    Ok(n) => eprintln!(
                        "json import: background backfill complete — {n} more drawers indexed to full coverage"
                    ),
                    Err(e) => eprintln!("json import: background backfill failed: {e}"),
                }
                if let Ok(coord) = bg_coord.lock() {
                    coord.close_derived_rebuild_span(&bg_handle, span);
                }
            });
        if let Err(e) = spawned {
            eprintln!("json import: background backfill could not start: {e}");
            if let Ok(coord) = span_coord.lock() {
                coord.close_derived_rebuild_span(&open.handle, span);
            }
        }
    } else {
        spawn_fact_vector_pass(&open.coord, &open.handle, now);
    }
    Ok(JsonImportReceipt {
        seed_name: report.seed_name,
        drawers_written: report.drawers_written,
        facts_written: report.facts_written,
        tunnels_created: report.tunnels_created,
        enqueued_for_encode: report.enqueued_for_encode,
        subjects_provided: report.subjects_provided,
        subjects_debt: report.subjects_debt,
        seed_sha256: report.seed_sha256,
        drawer_id_by_record_id: report.drawer_id_by_record_id,
    })
}

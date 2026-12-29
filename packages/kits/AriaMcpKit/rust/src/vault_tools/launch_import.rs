// `launch_import` is one function body longer than 150 lines. Splitting it would
// need a logic edit, so it stays whole in this file, over the 150-line limit.

use crate::dispatch::wall_now;
use crate::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use genius_locus_kit::EncodeSpeed;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use vault_kit::{DrawerMapping, ImportReport, ObsidianAdapter, VaultBridge};
use super::import_dataset_notes::import_dataset_notes;
use super::scan_dataset_notes::scan_dataset_notes;
use super::{hash_all_notes, ImportJobResult, LaunchImportError, VaultJobKind, VaultJobLaunch, VaultJobLedger, VaultJobRecord, VaultJobResult};

/// Shared direct import core.  It retains the synchronous Rust completion
/// semantics and returns the terminal receipt without text reconstruction, or
/// a `LaunchImportError` when no job ran to completion.
pub fn launch_import(
    args: &BTreeMap<String, serving_lib::JsonValue>,
    registry: &EstateRegistry,
    vault_path: &Path,
    ledger: &VaultJobLedger,
) -> Result<VaultJobLaunch, LaunchImportError> {
    // Taken before any work, so the job's elapsed time covers all of it.
    let started_millis = ledger.start();
    // Step 1: enumerate all .md notes for the note_count response field and
    // for building the non-dataset path set used by the filtered bridge import.
    //
    // `hash_all_notes` is a pure filesystem enumeration — no estate I/O.
    // On error (e.g. vault path does not exist), default to an empty map;
    // the bridge import will surface the real error below.
    //
    // The Rust backend has no "running" slot concept: `ledger.record_started()`
    // is only called AFTER the bridge completes successfully. A `hash_all_notes` failure
    // is swallowed with `unwrap_or_default` and the bridge call below handles the real
    // error. The HTTP server's `dispatch_gate` serialises its calls; no TOCTOU risk.
    let all_md_notes = hash_all_notes(vault_path).unwrap_or_default();
    let note_count = all_md_notes.len();

    // Step 2: scan the vault for dataset handle notes (contentKind: 7).
    //
    // Dataset notes are excluded from the bridge import because DrawerMapping
    // does not re-honour `contentKind` on import — importing them via the
    // standard bridge path would create drawers with contentKind=0 (wrong).
    // Instead, they are imported through GLK's governed `file_dataset` path
    // after the bridge finishes.
    //
    // Scan failure is non-fatal: fall back to a full (unfiltered) bridge import.
    let dataset_notes = scan_dataset_notes(vault_path).unwrap_or_default();
    let dataset_note_paths: HashSet<String> =
        dataset_notes.iter().map(|(p, _, _)| p.clone()).collect();

    // Non-dataset paths: the set of .md paths the bridge import will process.
    // When there are no dataset notes, all paths go through the full bridge.
    let non_dataset_paths: HashSet<String> = if dataset_notes.is_empty() {
        HashSet::new() // unused — full import used below
    } else {
        all_md_notes
            .keys()
            .filter(|p| !dataset_note_paths.contains(*p))
            .cloned()
            .collect()
    };

    let open = registry.resolve_direct(args).map_err(LaunchImportError::Refused)?;

    // Step 3: mode argument (encode SPEED; WRITE strategy is auto size-gated).
    let mode = match args.get("mode").and_then(|v| v.as_str()).map(|s| s.to_lowercase()) {
        None => EncodeSpeed::Foreground,
        Some(ref s) if s == "foreground" => EncodeSpeed::Foreground,
        Some(ref s) if s == "background" => EncodeSpeed::Background,
        Some(_) => {
            return Err(LaunchImportError::Refused(JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                "mode must be \"foreground\" or \"background\"; omit it to use the default (foreground)",
            )));
        }
    };

    let storage_opt = open.store.storage();
    let dataset_store_opt = storage_opt
        .as_ref()
        .and_then(|s| s.dataset_store().ok());

    // Step 5: bridge import for non-dataset notes.
    let mut bridge = VaultBridge::new(
        Arc::clone(&open.coord),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::default(),
    );

    // The VaultBridge takes `now` as epoch milliseconds (i64).
    let now_ms = wall_now();

    let report: ImportReport = if dataset_notes.is_empty() {
        // No dataset notes: use the full unfiltered import.
        bridge
            .import_vault(vault_path, &open.handle, now_ms, None, mode)
            .map_err(|failure| LaunchImportError::Bridge { step: "bridge import", failure })?
    } else {
        // Exclude dataset note paths from the bridge import so the bridge
        // does not create wrong-contentKind drawers for them.
        bridge
            .import_vault_filtered(
                vault_path,
                &non_dataset_paths,
                &open.handle,
                now_ms,
                None,
                mode,
            )
            .map_err(|failure| LaunchImportError::Bridge { step: "bridge filtered import", failure })?
    };

    drop(bridge);

    // Step 6: file dataset notes through the narrow GLK filing seam.
    let mut dataset_imported = 0usize;
    let mut dataset_warnings: Vec<String> = Vec::new();

    if !dataset_notes.is_empty() {
        match dataset_store_opt {
            None => {
                dataset_warnings.push(
                    "vault_import: estate has no DatasetStore — dataset notes skipped".to_string(),
                );
            }
            Some(ref ds) => {
                let coord = open.coord.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                dataset_imported = import_dataset_notes(
                    vault_path,
                    &dataset_notes,
                    ds.as_ref(),
                    &coord,
                    &open.handle,
                    now_ms,
                    &mut dataset_warnings,
                );
            }
        }
    }

    // Step 7: record the completed job in the ledger.
    let job_id = uuid::Uuid::new_v4();
    let import_result = ImportJobResult {
        drawers_written: report.drawers_written as i64,
        drawers_updated: report.drawers_updated as i64,
        items_skipped: report.items_skipped as i64,
        tunnels_created: report.tunnels_created as i64,
        fdc_classified: report.fdc_classified as i64,
        fdc_unclassified: report.fdc_unclassified as i64,
        drawers_skipped_unchanged: report.drawers_skipped_unchanged as i64,
        drawers_skipped_tombstoned: report.drawers_skipped_tombstoned as i64,
    };
    ledger.record_started(VaultJobRecord {
        job_id: job_id.to_string(),
        kind: VaultJobKind::Import,
        vault_path: vault_path.to_string_lossy().into_owned(),
        result: VaultJobResult::Imported(import_result.clone()),
    }, started_millis);
    Ok(VaultJobLaunch {
        job_id,
        kind: VaultJobKind::Import,
        vault_path: vault_path.to_string_lossy().into_owned(),
        scope: None,
        note_count: Some(note_count),
        datasets_processed: dataset_imported,
        warnings: dataset_warnings,
        result: VaultJobResult::Imported(import_result),
    })
}

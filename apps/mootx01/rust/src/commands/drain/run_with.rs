//! commands/drain/run_with.rs — `run_with`, the finisher's body. Over 150 lines: its steps after the manifest refresh
//! run in one order against one estate, and a closed estate ends them early through one labelled block.

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use aria_mcp::estate_registry::{DrainStatus, EstateRegistry, EstateOpening};
use genius_locus_kit::{EstateBackend, EstateManifestEncryption, EstateOpenPosture};

use super::close_estates::close_estates;
use super::drain_roots_still_owed::drain_roots_still_owed;
use super::owner::OWNER;
use super::pay_settle_order::pay_settle_order;
use super::refresh_manifest::refresh_manifest;
use crate::commands::basis_retrain_owed_error_line::basis_retrain_owed_error_line;
use crate::commands::basis_retrain_pay_line::basis_retrain_pay_line;
use crate::commands::closed_estate_line::closed_estate_line;
use crate::commands::drain_owed_sweep::{drain_owed_sweep, ENCODE_WAIT_CAP};
use crate::commands::pending_notice_line;
use crate::commands::requested_posture::refusal_line;
use crate::exit;

pub fn run_with(db: Option<String>, settled: Option<&dyn Fn(&Path)>, opened: Option<&dyn Fn(&EstateRegistry)>) -> ExitCode {

    // The estate is the catalog's: the `--db` value (a registered name or a
    // transient path), else the active estate. Routes through the funnel (Windows base-directory adoption +
    // catalog open) so the adoption always precedes the open.
    let record = match crate::core::estate_open::catalog(db.as_deref()) {
        Ok(catalog) => catalog.active().clone(),
        Err(e) => {
            eprintln!("mootx01 drain: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if record.backend != EstateBackend::Sqlite {
        eprintln!("mootx01 drain: estate '{}' is not a SQLite estate — nothing to drain here", record.name);
        return ExitCode::from(exit::OK);
    }
    let estate_path = record.database_path();
    if !estate_path.exists() {
        return ExitCode::from(exit::OK); // nothing to drain
    }
    let estate = estate_path.to_string_lossy().into_owned();
    let (open_posture, config, declaration) = match EstateOpenPosture::resolve_with_key_origin(&record) {
        Ok((p, config, _key_origin, declaration)) => (p, config, declaration),
        Err(e) => {
            eprintln!("mootx01 drain: estate encryption posture unavailable: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if let Err(mismatch) = declaration.map_or(Ok(()), |declared| {
        EstateOpenPosture::require_requested_posture(&record, declared)
    }) {
        eprintln!("{}", refusal_line("drain", &mismatch));
        return ExitCode::from(exit::FAILURE);
    }

    // A key beside this plaintext estate is named before the open. The
    // open stays plaintext; `mootx01 upgrade` is what encrypts it.
    if let Some(line) = pending_notice_line("drain", &open_posture) {
        eprintln!("{line}");
    }

    let opening = EstateOpening { seed_charters: false, ..EstateOpening::for_record(&record) };
    let manifest_encryption = EstateManifestEncryption::for_config(&config);
    let reg = match EstateRegistry::new_sqlite_with(&estate, OWNER, opening.clone(), config) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("mootx01 drain: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if let Some(opened) = opened {
        opened(&reg);
    }
    // drain's start instant: the manifest refresh, the owed sweep and the
    // encode-status poll take it.
    let now_millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0);
    if !refresh_manifest(&reg, &record, manifest_encryption, declaration, now_millis) {
        return ExitCode::from(exit::FAILURE);
    }
    let handle = reg.default.handle;

    // Poll the drain status (same surface as moot_drain_status) until the
    // ENCODE drain is idle — the queue is empty whether this process drained
    // it (held the lease) or a resident did. This poll and the sweep's drain
    // wait before it are each capped by `ENCODE_WAIT_CAP`, so neither can hang
    // forever; the duty settle loops below have no such cap.
    //
    // Keyed on the encode drain only via `DrainStatus::encode_settled`: the
    // "distillation" entry can only
    // settle via a `moot_distill` sweep or the hourly standing signal —
    // neither of which this command runs — so polling ALL drains would spin
    // to ENCODE_WAIT_CAP holding the encode DrainLease and wedge the next serve
    // session's encode queue. This finisher's contract is the encode queue
    // and its lease; it exits as soon as that is settled.
    //
    // First, queue what no job covers: a drawer with neither index state nor
    // an encode job (an import killed before its enqueue, a claimant that died)
    // is owed work the queue depth does not show. The status counts it as
    // pending (`encode_unqueued_owed`), but only a sweep queues it, so the
    // finisher runs the sweep when that count is non-zero, with
    // `ENCODE_WAIT_CAP` as the budget for its drain wait. A failed count is
    // never queued on. When the count or the queue fails, the sweep warns, or,
    // when either finds the estate no longer open, prints the closed-estate
    // line and answers `true`, and the drain then skips every step that needs
    // the estate. A poisoned lock counts as 0.
    let unqueued = match reg.coord.lock() {
        Ok(coord) => coord.encode_unqueued_owed(&handle),
        Err(_) => Ok(0),
    };
    let mut closed = drain_owed_sweep(
        unqueued,
        &reg.coord,
        &handle,
        now_millis,
        aria_mcp::interface_tools::queue_unqueued_encode_owed,
        &mut |line| eprintln!("{line}"),
    );
    // A monotonic wait cap on this poll, not the command clock.
    let deadline = Instant::now() + ENCODE_WAIT_CAP;
    while !closed && Instant::now() < deadline {
        // A failed status read or a poisoned lock counts as settled; a read
        // that finds the estate closed prints the closed-estate line and ends
        // the wait unsettled.
        let idle = match reg.coord.lock() {
            Ok(coord) => match coord.drain_statuses_at(&handle, now_millis) {
                Ok(d) => DrainStatus::encode_settled(&d),
                Err(e) => {
                    if let Some(line) = closed_estate_line("drain", "encode queue wait", &e) {
                        eprintln!("{line}");
                        closed = true;
                    }
                    true
                }
            },
            Err(_) => true,
        };
        if idle {
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    if !closed {
        eprintln!("mootx01 drain: encode queue settled for {estate}");
    }
    let mut roots_owed = false;
    'open: {
        if closed {
            break 'open;
        }
        // The basis retrain's heartbeat (a retrain-basis job the resident queued
        // may settle here): one stderr line per report, like the duty lines below.
        if let Ok(coord) = reg.coord.lock() {
            coord.set_rebuild_progress_observer(&handle, Some(std::sync::Arc::new(|p: &genius_locus_kit::coordinator::RebuildProgress| {
                eprintln!("mootx01 reindex: {} {} — {}/{}", p.phase.as_str(), p.model_id, p.done, p.total);
            })));
            // A full container-centroid rebuild runs for minutes inside one span
            // batch: one line per 10,000 sources folded.
            coord.set_centroid_rebuild_progress_observer(&handle, Some(std::sync::Arc::new(|p: &genius_locus_kit::coordinator::CentroidRebuildProgress| {
                eprintln!("mootx01 drain: container centroids — {}/{} sources", p.done, p.total);
            })));
        }

        let fact_settings_directory: Option<&std::path::Path> =
            if opening.federate { None } else { Some(record.directory.as_path()) };
        aria_mcp::runtime::configure_duty_limits_from_settings(&reg.coord, &handle, fact_settings_directory);
        match super::drain_mootai_absent_line::drain_mootai_absent_line(std::env::current_exe()) {
            Some(line) => eprintln!("{line}"),
            None => {
                aria_mcp::runtime::activate_recall_compression_from_settings(&handle, fact_settings_directory);
                let _ = aria_mcp::runtime::activate_lattice_scorer_from_settings(
                    &reg.coord, &handle, fact_settings_directory);
            }
        }
        if pay_settle_order(&reg, &handle, fact_settings_directory) {
            break 'open;
        }
        {
            use genius_locus_kit::brain::duty_queue::{DutyKind, RetrainBasisReason};
            match reg.coord.lock() {
                Ok(mut coord) => match coord.basis_retrain_owed(&handle) {
                    Ok(true) => {
                        let retrain_now_ms = substrate_types::epoch_millis::epoch_millis_from_secs(aria_mcp::dream_runner::wall_now_epoch_secs());
                        let queued = coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, retrain_now_ms);
                        if let Some(line) = basis_retrain_pay_line(queued, || {
                            coord.pay_duty_until_settled(&handle, DutyKind::RetrainBasis, retrain_now_ms)
                        }) {
                            eprintln!("{line}");
                        }
                    }
                    Ok(false) => {}
                    Err(error) => eprintln!("{}", basis_retrain_owed_error_line(&error)),
                },
                Err(error) => eprintln!("mootx01 drain warning: basis retrain skipped — coordinator lock poisoned: {error}"),
            }
        }
        roots_owed = drain_roots_still_owed(&reg, &handle);
    }
    close_estates(&reg, &record.directory);
    drop(reg);
    if roots_owed {
        eprintln!("mootx01 drain: roots still owed for {}", record.name);
        return ExitCode::from(exit::FAILURE);
    }
    eprintln!("mootx01 drain: duties settled for {estate} — estate closed, exiting");
    if let Some(settled) = settled {
        settled(&record.directory);
    }
    ExitCode::from(exit::OK)
}

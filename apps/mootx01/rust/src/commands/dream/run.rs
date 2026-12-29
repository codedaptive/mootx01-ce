//! commands/dream/run.rs — `run`, the `mootx01 dream` coordinator, with the owner and lease guard only it uses.

use std::process::ExitCode;

use aria_mcp::estate_registry::EstateOpening;
use genius_locus_kit::{EstateBackend, EstateManifestEncryption, EstateOpenPosture};
use queuekit::DrainLease;

use super::alpha_cycle_log_line;
use super::mint_dream_session_id::mint_dream_session_id;
use super::refresh_manifest_after_open::refresh_manifest_after_open;
use crate::commands::pending_notice_line;
use crate::commands::requested_posture::refusal_line;
use crate::commands::run_dreaming_cycle::run_dreaming_cycle;
use crate::exit;

/// Host identity used when opening the estate. Cosmetic only — the dream
/// command writes dreamed tunnels and no new memories of its own, so provenance is stamped by GLK.
const OWNER: &str = "aria-mcp-default";

pub fn run(db: Option<String>) -> ExitCode {
    // Detach into our own session (mirrors drain/run.rs). A spawned child already
    // survives the parent's pid death on Unix; setsid hardens against group signals
    // so a SIGKILL aimed at the spawning stdio serve does not also kill us.
    #[cfg(unix)]
    // SAFETY: setsid is a plain libc syscall with no aliasing concerns.
    unsafe {
        libc::setsid();
    }

    // The estate is the catalog's: the `--db` value the spawning serve was
    // launched with (a registered name or a transient path), else the active
    // estate. Routes through the funnel (Windows base-directory adoption +
    // catalog open) so the adoption always precedes the open.
    let record = match crate::core::estate_open::catalog(db.as_deref()) {
        Ok(catalog) => catalog.active().clone(),
        Err(e) => {
            eprintln!("mootx01 dream: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if record.backend != EstateBackend::Sqlite {
        eprintln!("mootx01 dream: estate '{}' is not a SQLite estate — exiting", record.name);
        return ExitCode::from(exit::OK);
    }
    let estate_path = record.database_path();
    let estate = estate_path.to_string_lossy().into_owned();

    if !estate_path.exists() {
        eprintln!("mootx01 dream: estate file does not exist — exiting");
        return ExitCode::from(exit::OK);
    }
    let (open_posture, config, declaration) = match EstateOpenPosture::resolve_with_key_origin(&record) {
        Ok((p, config, _key_origin, declaration)) => (p, config, declaration),
        Err(e) => {
            eprintln!("mootx01 dream: estate encryption posture unavailable: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if let Err(mismatch) = declaration.map_or(Ok(()), |declared| {
        EstateOpenPosture::require_requested_posture(&record, declared)
    }) {
        eprintln!("{}", refusal_line("dream", &mismatch));
        return ExitCode::from(exit::FAILURE);
    }
    // A key beside this plaintext estate is named before the open. The
    // open stays plaintext; `mootx01 upgrade` is what encrypts it.
    if let Some(line) = pending_notice_line("dream", &open_posture) {
        eprintln!("{line}");
    }
    // The record's kind decides federation; a dreamer never seeds charters.
    let opening = EstateOpening { seed_charters: false, ..EstateOpening::for_record(&record) };

    // The dreaming lease file lives beside queue.sqlite (parent directory of the
    // estate SQLite file), keyed by "dreaming". This is fully independent of the
    // encode drain lease ("encode.drain.lease") — both can be held simultaneously
    // Drain leases are scoped by estate and stream.
    let lease_dir = record.directory.clone();

    // Per-process instance token: UUID v4 nonce so a reused PID after a crash
    // cannot impersonate the prior lease holder.
    let instance_token = uuid::Uuid::new_v4().to_string();
    let lease = DrainLease::new(&lease_dir, "dreaming", instance_token.clone());

    // Acquire the dreaming lease. If another dreamer holds a fresh lease, exit
    // immediately — stampede prevention; the other dreamer will process the queue.
    let now_secs = aria_mcp::dream_runner::wall_now_epoch_secs();
    if !lease.try_acquire(now_secs) {
        eprintln!("mootx01 dream: dreaming lease held by another process — exiting (another dreamer is running)");
        return ExitCode::from(exit::OK);
    }
    // Release the lease on any exit path. `DrainLease::release` only removes the
    // file if this process still holds it (owner-check), so it is safe to call
    // unconditionally.
    let _guard = LeaseGuard(&lease);
    // Heartbeat for the whole run (§ DUTY_LIFECYCLE). The thread writes the
    // same owner token through a twin handle, so ownership never changes.
    let (heartbeat_stop, stop) = std::sync::mpsc::channel::<()>();
    let heartbeat = {
        let twin = DrainLease::new(&lease_dir, "dreaming", instance_token);
        std::thread::spawn(move || {
            let interval = std::time::Duration::from_secs_f64(queuekit::DRAIN_LEASE_HEARTBEAT_SECS);
            // A stop message (or disconnected sender) wakes the wait immediately;
            // only an elapsed interval writes another heartbeat.
            while matches!(
                stop.recv_timeout(interval),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ) {
                // Liveness clock for the lease, not the command clock: it never feeds the cycle.
                twin.heartbeat(aria_mcp::dream_runner::wall_now_epoch_secs());
            }
        })
    };

    let manifest_encryption = EstateManifestEncryption::for_config(&config);
    let refresh_manifest = || refresh_manifest_after_open(&record, manifest_encryption, declaration, now_secs);
    let session_id = mint_dream_session_id();
    let result = run_dreaming_cycle(&estate, OWNER, opening, config, now_secs, &session_id, refresh_manifest);
    match &result {
        Ok(r) if r.cycle_ran => {
            eprintln!("{}", alpha_cycle_log_line(r, &record.name));
        }
        Ok(_) => {
            // REM-ALPHA did not run (empty queue or not mountable) — already logged
            // inside run_one_dreaming_cycle_with_after_open.
        }
        Err(e) => {
            // Prints the refusal line for a refused duty stamp, the closed-estate line naming the step for a closed
            // estate, the fatal open/wiring line for a failed estate open or a failed manifest refresh, else a cycle
            // error; the command exits 1 and the lease guard still releases the lease.
            eprintln!("{}", super::dream_error_line::dream_error_line(e));
        }
    }

    // Stop the heartbeat before the guard releases the lease.
    let _ = heartbeat_stop.send(());
    let _ = heartbeat.join();
    ExitCode::from(super::dream_exit_code::dream_exit_code(&result))
}

/// RAII guard that releases the DrainLease when dropped (clean exit or panic).
struct LeaseGuard<'a>(&'a DrainLease);

impl<'a> Drop for LeaseGuard<'a> {
    fn drop(&mut self) {
        self.0.release();
    }
}

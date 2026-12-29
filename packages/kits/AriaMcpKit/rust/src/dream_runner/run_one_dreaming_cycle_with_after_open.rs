//! `run_one_dreaming_cycle_with_after_open`: one `mootx01 dream` run: the
//! caller's after-open step, the due REM cycles, then the model batches, then
//! the duty pass.

use std::path::Path;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::EstateRecord;

use crate::estate_registry::EstateRegistry;

#[cfg(feature = "test-seams")]
use super::take_dream_hlc_for_testing;
use super::run_rem_cycles::run_rem_cycles;
use super::{configure_onnx_runtime_then_open, pay_dream_duties, pay_model_batches, DreamRunError, DreamRunResult};

/// Open the addressed SQLite estate, run the caller's `after_open` step, run
/// every due cycle of the shared REM
/// dispatch table — ALPHA (queue non-empty), THETA (24h cadence), BETA (7d
/// cadence), OMEGA (14d cadence) — then pay the model batches (fact
/// extraction, lattice score) and the duty pass (subject backfill, chest
/// re-bin, anomaly sweep, wing-lexicon, room-topics, span encode). Every
/// batch runs even when no REM cycle is due or the ALPHA queue is empty.
///
/// # After-open step
///
/// `after_open` is the caller's one step after the open and before REM (for
/// mootx01, the estate-manifest refresh after the migration chain). It runs
/// once, while this function holds the open registry (the coordinator lock is
/// not held), so it must not open the same estate again. It does not run when
/// the estate file is absent or the open fails.
///
/// # Encryption
///
/// `encryption_config` is the config the caller resolved
/// (GeniusLocusKit `EstateOpenPosture::resolve`), or
/// `EstateEncryptionConfig::plaintext()` when it resolves none. An `off()`
/// config loads no key, and the open refuses a file that is not plaintext
/// (`EstateOpen`).
///
/// # Lease
///
/// The DrainLease is the CALLER'S responsibility — the `dream` command acquires
/// it before calling this function and releases it after. This function does not
/// touch the lease file.
///
/// # Determinism
///
/// `now_epoch_secs` is injected by the caller (wall-clock at the start of the
/// command). REM cadence checks, recall windows, cycle methods, the sinks'
/// diary and proposal row timestamps and the duty pass use that instant. The
/// `dreamStart` and `dreamEnd` markers carry the later of that instant and the
/// estate clock, which never runs backward
/// (LocusKit `estate_clock`). The lattice-score batch and the fact-extraction
/// status deliberately read current wall time instead, so the whole function
/// is not replay-deterministic.
///
/// `session_id` is the dream session id, minted by the caller once per run
/// (the access surface mints the id; NeuronKit only writes it into the
/// `dreamStart` and `dreamEnd` markers). Only the ALPHA cycle takes the id and
/// writes those markers; the THETA, BETA and OMEGA kinds write no bracket.
/// This function never mints an id.
///
/// # Errors
///
/// The after-open step runs first, then the REM cycles. Every error below
/// ends the run with no later step.
///
/// - `EstateOpen` if the estate cannot be opened.
/// - `AfterOpen` if the after-open step fails; carries its error text.
/// - `CoordinatorLockPoisoned` if the coordinator lock is poisoned when the
///   REM cycles, the fact-extraction preference read or the duty pass takes it.
/// - `EstateNotOpen` if the estate is not open (closed, never opened, or
///   mid-close) when a REM reader ("dreaming cycle"), the
///   fact-extraction preference read, the fact-extraction batch, the lattice
///   scorer activation, the lattice-score batch or the duty pass reaches it,
///   carrying the step that met the closed estate.
/// - `FactExtractionPreferenceRead` if the fact-extraction preference read
///   fails for another reason.
/// - `DutyRefused` if the HLC refuses a fact-extraction, lattice-score or
///   duty-pass stamp (clock exhaustion is terminal).
/// - `LatticeScorerActivation` or `LatticeDuty` if the configured lattice
///   scorer cannot be activated (estate still open) or its batch fails
///   (`pay_model_batches`).
///
/// Any other REM reader error prints a warning and skips that cycle. Other
/// fact-extraction failures and duty-pass enqueue and drain errors are
/// logged and non-fatal, as are sink write failures. The result's
/// `dreamed_tunnel_pairs` counts the pairs offered to the ALPHA sink and
/// `theta_proposals_emitted` the proposals offered to the THETA sink, not
/// successful writes; write failures do not reduce them.
pub fn run_one_dreaming_cycle_with_after_open(
    estate_path: &str,
    owner: &str,
    opening: crate::estate_registry::EstateOpening,
    encryption_config: persistence_kit::EstateEncryptionConfig,
    now_epoch_secs: f64,
    session_id: &str,
    after_open: impl FnOnce() -> Result<(), String>,
) -> Result<DreamRunResult, DreamRunError> {
    // Nothing to do if the estate file does not exist.
    if !Path::new(estate_path).exists() {
        return Ok(DreamRunResult::nothing_ran());
    }
    let directory = Path::new(estate_path).parent().unwrap_or(Path::new(""));
    let record = EstateRecord::new(directory.file_name().unwrap_or_default().to_string_lossy(), directory);
    crate::estate_registry::require_config_posture(&record, &encryption_config).map_err(DreamRunError::EstateOpen)?;
    let encryption_config = crate::estate_registry::create_open_config(
        Path::new(estate_path),
        encryption_config,
        opening.install_key_backup.as_ref(),
        crate::estate_posture::EstatePosture::from_process_environment().is_frozen(),
    )
    .map_err(DreamRunError::EstateOpen)?;

    // Open the estate as `opening` and `encryption_config` say: the open
    // wires corpus + VectorStore + encode queue (semantic recall layer). The
    // dreaming queue is a separate lazy-mount (`run_rem_cycles`) — it is NOT wired here.
    let (reg, fact_settings_directory) = configure_onnx_runtime_then_open(
        estate_path,
        owner,
        opening,
        crate::runtime::configure_onnx_runtime_from_settings,
        |path, owner, opening| {
            EstateRegistry::new_sqlite_with(path, owner, opening, encryption_config)
                .map_err(|e| e.to_string())
        },
    )
    .map_err(DreamRunError::EstateOpen)?;
    let handle = reg.default.handle.clone();
    #[cfg(feature = "test-seams")]
    if let Some(hlc) = take_dream_hlc_for_testing() {
        if let Ok(coord) = reg.coord.lock() {
            coord.set_dreaming_hlc_for_testing(&handle, hlc);
        }
    }
    #[cfg(feature = "test-seams")]
    super::record_dream_step("after open");
    after_open().map_err(DreamRunError::AfterOpen)?;

    let result = run_rem_cycles(&reg.coord, &handle, estate_path, now_epoch_secs, session_id)?;

    pay_model_batches::pay_model_batches(&reg.coord, &handle, fact_settings_directory,
        crate::runtime::build_fact_extraction_cycle(&reg.coord, handle, fact_settings_directory, None))?;
    pay_dream_duties::pay_dream_duties(&reg.coord, &handle, &[DutyKind::SubjectBackfill, DutyKind::ChestRebin,
        DutyKind::AnomalySweep, DutyKind::WingLexicon, DutyKind::RoomTopics, DutyKind::SpanEncode],
        substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs))?;

    Ok(result)
}

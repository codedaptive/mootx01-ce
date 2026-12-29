//! commands/reindex/run.rs — `run`, the `mootx01 reindex --lane keyword` entry
//! point, with the owner only it uses.

use std::process::ExitCode;

use genius_locus_kit::{EstateBackend, EstateOpenPosture};

use super::refuse_historical::refuse_historical;
use crate::commands::requested_posture::refusal_line;
use crate::commands::upgrade::{with_resident_daemon_quiesced, PlatformDaemon};
use crate::commands::wall_now_millis::wall_now_millis;
use crate::exit;

/// Host identity for the open (the registry's production default). The pass
/// writes no memories, so this is cosmetic provenance only.
const OWNER: &str = "aria-mcp-default";

/// Run the keyword-only reindex on the `--db` estate (else the active one).
/// `lane` is already validated by the parser (`cli::REINDEX_LANES`).
pub fn run(lane: String, db: Option<String>) -> ExitCode {
    debug_assert_eq!(lane, "keyword");
    let record = match crate::core::estate_open::catalog(db.as_deref()) {
        Ok(catalog) => catalog.active().clone(),
        Err(e) => {
            eprintln!("mootx01 reindex: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if record.backend != EstateBackend::Sqlite {
        eprintln!("mootx01 reindex: estate '{}' is not a SQLite estate — no keyword index here", record.name);
        return ExitCode::from(exit::FAILURE);
    }
    let estate_path = record.database_path();
    if !estate_path.exists() {
        eprintln!("mootx01 reindex: no estate database at {}", estate_path.display());
        return ExitCode::from(exit::FAILURE);
    }
    let declaration = match EstateOpenPosture::resolve_with_key_origin(&record) {
        Ok((_posture, _encryption, _key_origin, declaration)) => declaration,
        Err(e) => {
            eprintln!("mootx01 reindex: estate encryption key unavailable: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if let Err(mismatch) = declaration.map_or(Ok(()), |declared| {
        EstateOpenPosture::require_requested_posture(&record, declared)
    }) {
        eprintln!("{}", refusal_line("reindex", &mismatch));
        return ExitCode::from(exit::FAILURE);
    }
    // The stamp refusal runs before the resident quiesce, so a refused pass
    // neither stops nor restarts a resident serving this estate. The stamp read
    // needs no resident stop: a WAL reader does not block the resident's writer.
    if let Err(code) = refuse_historical(&estate_path) {
        return code;
    }
    // Swift applies the same stamp checks later, at `GLKMigrationCatalog.prepare`,
    // inside its resident quiesce and after the kit has opened the estate. In this
    // port the byte-identical guarantee holds because nothing opens the estate for
    // migration before the stamp has been read.
    let estate = estate_path.to_string_lossy().into_owned();
    let now_ms = wall_now_millis();
    let outcome = with_resident_daemon_quiesced(&record.pid_path(), "keyword reindex", &PlatformDaemon, || {
        let (reg, _report) = aria_mcp::estate_registry::EstateRegistry::new_sqlite_for_maintenance_with_report_at(&estate, OWNER, now_ms)?;
        let coord = reg.coord.lock().map_err(|e| e.to_string())?;
        coord.reindex_keywords(&reg.default.handle).map_err(|e| e.to_string())
    });
    match outcome {
        None => {
            eprintln!("mootx01 reindex: the resident daemon serving this estate would not stop; nothing was changed");
            ExitCode::from(exit::FAILURE)
        }
        Some(Err(e)) => {
            eprintln!("mootx01 reindex: keyword reindex failed: {e}");
            ExitCode::from(exit::FAILURE)
        }
        Some(Ok(None)) => {
            eprintln!("mootx01 reindex: estate '{}' has no corpus — no keyword index to rebuild", record.name);
            ExitCode::from(exit::OK)
        }
        Some(Ok(Some(report))) => {
            println!(
                "mootx01 reindex: keyword index rebuilt for {} drawer(s); {} indexed id(s) without a source record left as they are",
                report.reindexed, report.missing
            );
            ExitCode::from(exit::OK)
        }
    }
}

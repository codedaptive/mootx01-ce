// main.rs stays past the 150-line limit (small-files rule 3): fn main is one function, and USAGE stays at the crate root so parse_arguments reads it without wider access.
//! `aria-mcp` binary entry point.
//!
//! The full runtime — telemetry wiring (stats store path from configuration directory) and transport
//! selection (stdio default; resident HTTP + Autonomic Governor for a non-empty
//! `MOOTX01_HTTP_PORT`) — lives in `aria_mcp::runtime::run`. This binary
//! parses arguments and selects the estate; the posture each estate opens with
//! is ARIA_MCP_SERVER_SPEC §5 items 1 and 3. The estate is selected through the estate
//! catalog (S-139): `--db <name>` selects a registered estate by name, and
//! `--db <dir>/<name>` selects the registered record whose directory is the
//! canonical `<dir>/<name>/`, opening it under its registered posture; only a
//! path no registered record owns attaches a transient record. With no `--db`
//! the active estate is served; `--in-memory` selects the in-memory backend.
//! No environment value names an estate.
//!
//! A live `--in-memory` serve opens the catalog and resolves the record first,
//! so a bad `--db` is refused before backend selection. It serves transient —
//! no federation identity or charter drawers (ARIA_MCP_SERVER_SPEC §5 items 2-3).
//! Main refuses frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT`
//! with one stderr line before any catalog open. A frozen serve opens the
//! catalog read-only, then refuses a SQLite record whose estate path is not a
//! regular file of at least one byte with one stderr line, before the encryption
//! posture is resolved, so a frozen run never creates an estate or mints its key.
//!
//! # Running, from the repository root
//!
//! ```sh
//! make build-one DIR=apps/aria-mcp-server/rust && ./cargo-target/debug/aria-mcp --db /tmp/scratch/x
//! ```

mod arguments;
mod frozen_in_memory_or_http_refusal;
mod frozen_missing_estate_refusal;
mod is_registered_opening;
mod parse_arguments;
mod report_encryption_pending;
mod report_plaintext_creation;
mod usage_error;

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::runtime::{parse_http_port, HttpPortSetting};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::{EstateBackend, EstateCatalog, EstateOpenPosture};
use frozen_in_memory_or_http_refusal::frozen_in_memory_or_http_refusal;
use frozen_missing_estate_refusal::frozen_missing_estate_refusal;
use is_registered_opening::is_registered_opening;
use parse_arguments::parse_arguments;
use report_encryption_pending::report_encryption_pending;
use report_plaintext_creation::report_plaintext_creation;
use usage_error::UsageError;

const USAGE: &str = "usage: aria-mcp [--db <name>|<dir>/<name>] [--in-memory]";

/// Exit code for a usage error. Fixed at 1 so a supervisor scripting on the
/// exit code sees one value for every usage refusal.
const USAGE_EXIT: i32 = 1;

fn main() {
    onnx_runtime_lib::disable_telemetry_at_program_start();
    let arguments = match parse_arguments(std::env::args().skip(1)) {
        Ok(arguments) => arguments,
        Err(UsageError(message)) => {
            eprintln!("{message}");
            std::process::exit(USAGE_EXIT);
        }
    };
    if arguments.help {
        println!("{USAGE}");
        return;
    }

    let posture = EstatePosture::resolve(
        false,
        std::env::var(EstatePosture::ENVIRONMENT_KEY).ok().as_deref(),
    );
    let http_port = std::env::var("MOOTX01_HTTP_PORT").ok();
    if let Some(refusal) = frozen_in_memory_or_http_refusal(
        posture,
        arguments.in_memory,
        http_port.as_deref(),
    ) {
        eprintln!("{refusal}");
        std::process::exit(1);
    }
    if let HttpPortSetting::Refused(refusal) = parse_http_port("ARIA_MCP", http_port.as_deref()) {
        eprintln!("{}", refusal.message());
        std::process::exit(1);
    }
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0);

    let catalog = match (posture.is_frozen(), arguments.db.as_deref()) {
        (true, Some(value)) => EstateCatalog::open_frozen_selecting(value),
        (true, None) => EstateCatalog::open_frozen(),
        (false, Some(value)) => EstateCatalog::open_selecting(value),
        (false, None) => EstateCatalog::open(),
    };
    let catalog = match catalog {
        Ok(catalog) => catalog,
        Err(error) => {
            eprintln!("aria-mcp: {error}");
            std::process::exit(1);
        }
    };
    let record = catalog.active().clone();

    let registered = is_registered_opening(&record.kind, arguments.in_memory);
    let estate = if arguments.in_memory {
        // `--in-memory` serves a TRANSIENT estate whatever the record says
        // (ARIA_MCP_SERVER_SPEC §5 item 2). Nothing survives the process, so no
        // federation identity is minted and no charter drawers are seeded — a
        // benchmark RAM arm measures the pool it imported and nothing else.
        eprintln!(
            "aria-mcp: estate '{}' IN-MEMORY — exists only for this process (transient: no federation, no charters)",
            record.name
        );
        RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT }
    } else {
        match &record.backend {
            EstateBackend::Postgresql { connection_string } => RuntimeEstate::Postgresql {
                connection_string: connection_string.clone(),
                opening: if registered { EstateOpening::REGISTERED } else { EstateOpening::TRANSIENT },
            },
            EstateBackend::Sqlite => {
                if let Some(refusal) = frozen_missing_estate_refusal(posture, &record.database_path()) {
                    eprintln!("{refusal}");
                    std::process::exit(1);
                }
                let (posture, config) = match EstateOpenPosture::resolve_with_key_origin(&record) {
                    Ok((posture, config, _key_origin, _manifest)) => (posture, config),
                    Err(error) => {
                        eprintln!("aria-mcp: estate encryption posture unavailable: {error}");
                        std::process::exit(1);
                    }
                };
                eprintln!(
                    "aria-mcp: estate '{}' [{:?}] at {}",
                    record.name, record.kind, record.directory.display()
                );
                if registered {
                    report_plaintext_creation(&posture, &record.manifest_path(), |line| eprintln!("{line}"));
                }
                report_encryption_pending(&posture, |line| eprintln!("{line}"));
                RuntimeEstate::Sqlite {
                    opening: if registered { EstateOpening::REGISTERED } else { EstateOpening::TRANSIENT },
                    encryption_config: config,
                    record,
                }
            }
        }
    };

    aria_mcp::runtime::run("mootx01", "", None, estate, false, now_ms);
}

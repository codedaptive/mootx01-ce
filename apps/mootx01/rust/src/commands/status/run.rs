//! commands/status/run.rs — `run`, the `mootx01 status` report, with the loopback
//! probe only it uses.

use std::net::TcpStream;
use std::process::ExitCode;
use std::time::Duration;

use genius_locus_kit::EstateCatalog;

use super::format_bytes::format_bytes;
use crate::commands::declared_posture_refusal::declared_posture_refusal;
use crate::core::home_dir::home_dir;
use crate::core::{clients, paths};
use crate::exit;

pub fn run() -> ExitCode {
    let data = EstateCatalog::configuration_directory();
    let home = home_dir();
    // Active estate, from the catalog. Status reports; it does not create the
    // catalog, so a machine that has never run install or serve says so.
    let active = EstateCatalog::load().map(|catalog| catalog.active().clone());

    println!("mootx01 status");
    println!("─────────────────────────────────");

    // Server liveness: daemon.port + TCP probe; PID from the active estate's
    // `estate.pid` marker (the served estate is the catalog's active record).
    let port_file = paths::daemon_port_file(&data);
    let pid_file = active
        .as_ref()
        .map(|record| record.pid_path())
        .unwrap_or_else(|_| data.join("estate.pid"));
    let live_port = paths::read_port_file(&port_file).filter(|&p| probe(p));
    match live_port {
        Some(_) => {
            let pid = crate::core::resident_marker::ResidentMarker::read(&pid_file).map(|m| m.pid);
            match pid {
                Some(pid) => println!("Server: running (PID {pid})"),
                None => println!("Server: running"),
            }
        }
        None => {
            println!("Server: not running");
            // Clean stale files if the daemon is gone.
            if port_file.exists() {
                let _ = std::fs::remove_file(&port_file);
            }
            if pid_file.exists() {
                let _ = std::fs::remove_file(&pid_file);
            }
        }
    }

    match &active {
        Ok(record) => {
            println!("Active estate: {}", record.name);
            // The fact chain's stage rows come from the same estate open as the
            // floor; an estate not yet created holds none, so every switch is at
            // its default.
            let mut chain_preferences: Result<aria_mcp::runtime::FactChainPreferences, String> = Ok(Default::default());
            let estate = record.database_path();
            match std::fs::metadata(&estate) {
                Ok(m) => {
                    println!("Estate file: {} ({})", estate.display(), format_bytes(m.len()));
                    // The floor and the fact chain's stage rows live in the estate (contract
                    // 2.0.0 C17; the preferences table), so this one open reads both.
                    // An unset floor reads as the default and
                    // says so: a judge package's default cut then applies in its place (the
                    // `Fact judge` line below names it).
                    if let Some(line) = declared_posture_refusal("status", record) {
                        eprintln!("{line}");
                        return ExitCode::from(exit::FAILURE);
                    }
                    let opened = crate::commands::preference::open_estate(&estate);
                    chain_preferences = opened.as_ref().map_err(String::clone).and_then(|open| {
                        let table = open.coordinator.preference_table(&open.handle).map_err(|e| format!("{e:?}"))?;
                        aria_mcp::runtime::FactChainPreferences::read(&table)
                    });
                    let floor = opened.and_then(|open| {
                        open.coordinator.stored_fact_confidence_floor(&open.handle).map_err(|e| e.to_string())
                    });
                    match floor {
                        Ok(floor) => println!("Fact confidence floor: {}{}",
                            genius_locus_kit::fact_confidence_floor_text(floor.unwrap_or(fact_extraction_kit::DEFAULT_CONFIDENCE_FLOOR)),
                            if floor.is_none() { " (unset)" } else { "" }),
                        Err(error) => println!("Fact confidence floor: unavailable ({error})"),
                    }
                }
                Err(_) => println!("Estate file: not yet created (run `mootx01 serve` to initialise)"),
            }
            // The model packages `mootx01 models install` placed for this
// estate's settings, each with its weights ID.
            let settings = crate::commands::models::settings_directory(record);
            let models = crate::commands::models::status_lines(&settings);
            println!("{}", if models.is_empty() { "Installed models: none" } else { "Installed models:" });
            for line in models { println!("{line}"); }
            // The fact chain's stage switches (package paths from the settings, stage rows from
            // the estate's preferences), each with its effective value and where it came from
// (setting, package or default).
            match chain_preferences {
                Ok(preferences) => for line in aria_mcp::runtime::fact_chain_status_lines(&settings, &preferences) { println!("{line}"); },
                Err(error) => {
                    println!("Fact threshold mode: unavailable ({error})");
                    println!("Fact judge: unavailable ({error})");
                }
            }
        }
        Err(error) => println!("Active estate: none ({error})"),
    }

    // Recorded mounts: the catalog's mounted list, active estate first. Read from
    // the catalog file only; a machine with no catalog omits the section.
    if let Ok(catalog) = EstateCatalog::load() {
        println!();
        println!("Recorded mounts:");
        for (index, name) in catalog.mounted().iter().enumerate() {
            let marker = if index == 0 { " (active)" } else { "" };
            println!("  {name}{marker}");
        }
    }

    println!();
    println!("Wired clients:");
    let mut found = false;
    for client in clients::supported() {
        if client.wired(&home) {
            println!("  ✓ {}", client.display_name);
            found = true;
        }
    }
    if !found {
        println!("  (none — run `mootx01 install` to wire clients)");
    }

    println!();
    ExitCode::from(exit::OK)
}

fn probe(port: u16) -> bool {
    TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(250),
    )
    .is_ok()
}

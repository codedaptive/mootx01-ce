//! moot-mgr binary — the observer/manager host entry point.
//!
//! Parses the CLI command and dispatches. One-shot store commands
//! (monitoring/retention/status) open the manager, run the command, print the
//! result, and exit. `serve` brings up the resident multi-plane host (loopback
//! HTTP read-API + gated local IPC control channel — UDS on Unix, named pipe on
//! Windows) and runs the retention loop on the configured cadence until the process is
//! terminated; no signal handler is installed (BUG-5, see MOOT_MGR_INTERFACE.md).
//!
//! There is no FFI between the ports (docs/reference/MOOT_MGR_SPEC.md), so the
//! binary calls no Swift code. This crate's own source makes one set of
//! foreign calls, the libc memory-lock calls in resident_host/lock_memory_from_swap.rs; its
//! dependencies link C code (SQLCipher with a vendored OpenSSL, through
//! rusqlite).
//! It serves the language-neutral web dashboard assets over loopback HTTP and has no native GUI.

use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use moot_mgr::fatal_line::fatal_line;
use moot_mgr::manager::MootManager;
use moot_mgr::manager_cli::{self, ManagerCommand};
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

// The native sink is needed only on Windows. Its unit tests run in mootx01,
// which owns the file, so moot-mgr does not compile them again.
#[path = "../../../mootx01/rust/src/core/platform_log.rs"]
#[cfg(target_os = "windows")]
mod platform_log;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match manager_cli::parse(&args) {
        Some(c) => c,
        None => {
            eprintln!("{}", manager_cli::usage());
            return ExitCode::from(2);
        }
    };

    match command {
        ManagerCommand::Help => {
            println!("{}", manager_cli::usage());
            ExitCode::SUCCESS
        }
        ManagerCommand::Serve => run_serve(),
        // One-shot store commands.
        other => run_one_shot(&other),
    }
}

/// The current Unix time in seconds (the binary owns the wall clock; the engines
/// take an explicit `now`).
fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Open a manager, run a one-shot command, print the result, and exit.
///
/// A failure prints one fatal line on stderr (`moot_mgr::fatal_line`): the context
/// "cannot open store" when the store does not open, "command failed" when the command
/// fails, then the error's Display form with the config's private paths redacted.
fn run_one_shot(command: &ManagerCommand) -> ExitCode {
    let config = ManagerConfig::from_environment();
    // Collected before the config moves into the manager.
    let private_paths = config.private_paths();
    let mut manager = MootManager::new(config);
    if let Err(e) = manager.start() {
        eprintln!("{}", fatal_line("cannot open store", &e.to_string(), &private_paths));
        return ExitCode::FAILURE;
    }
    let result = manager_cli::run(command, &mut manager, now_secs());
    manager.stop();
    match result {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}", fatal_line("command failed", &e.to_string(), &private_paths));
            ExitCode::FAILURE
        }
    }
}

/// Bring up the resident host and block, running the retention loop on the
/// configured cadence until the process is terminated.
///
/// A failed start prints one fatal line (`moot_mgr::fatal_line`): "cannot start resident
/// host", then the error's Display form with the config's private paths redacted. The same
/// line goes to stderr and, on Windows, to the Event Log (`platform_log::report_fatal`,
/// which then applies its own word-level pass).
fn run_serve() -> ExitCode {
    let config = ResidentHostConfig::from_environment();
    let cadence = config.manager.retention_cadence_secs.max(1);
    // Collected before the config moves into the host.
    let private_paths = config.private_paths();
    let mut host = ResidentHost::new(config, now_secs());
    if let Err(e) = host.start() {
        let message = fatal_line("cannot start resident host", &e.to_string(), &private_paths);
        #[cfg(target_os = "windows")]
        platform_log::report_fatal(&message);
        eprintln!("{message}");
        return ExitCode::FAILURE;
    }
    eprintln!(
        "moot-mgr: resident host serving (HTTP :{})",
        host.bound_http_port()
    );
    // Retention loop: wake every `cadence` seconds and run one pass. The loop
    // owns the clock boundary; the store engines receive the computed cutoff.
    // This blocks the main thread for the life of the process (the HTTP listener
    // + UDS control channel serve on their own dedicated threads).
    loop {
        std::thread::sleep(std::time::Duration::from_secs(cadence as u64));
        let _ = host.run_retention_tick(now_secs());
    }
}

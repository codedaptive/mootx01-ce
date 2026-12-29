//! main.rs — moot-bridge CLI entry point.
//!
//!   moot-bridge --config <c.json>
//!
//! The AI client launches `moot-bridge --config c.json` as its memory MCP server.
//! Hand-rolled arg parsing (no clap) to hold the minimal-dependency line. stdout
//! is the client's JSON-RPC channel — NOTHING but JSON-RPC responses goes there;
//! all diagnostics + stats go to stderr.
//!
//! Stats leave this binary on stderr at shutdown and through `bridge_status`:
//! a latency summary per series and the total count of secondary write failures.
//! There is no stats-store sink (INTERFACE § 6).

use moot_bridge::config::BridgeConfig;
use std::io::{self, BufReader};

const USAGE: &str = "\
moot-bridge — a bridging MCP memory server.

USAGE:
  moot-bridge --config <c.json>

The AI client launches this as its single memory MCP server. For each WRITE the
primary's verbMap names, the bridge attempts a mirror to the other configured
backend (e.g. MemPalace AND mootx01) once the primary's reply has been written to
the client; the attempt finishes before the next client message is read, and a
failed mirror is counted, never returned. Every READ is
served from the current PRIMARY. The AI flips the primary mid-session with
the bridge_set_primary tool; bridge_status reports the current primary, a
latency summary per series and the total count of secondary write failures.
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        eprint!("{USAGE}");
        std::process::exit(if args.is_empty() { 1 } else { 0 });
    }

    let config_path = match option_value(&args, "--config") {
        Some(p) => p,
        None => {
            eprintln!("moot-bridge error: missing required option --config");
            std::process::exit(1);
        }
    };

    let config = match BridgeConfig::load(config_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("moot-bridge error: {e}");
            std::process::exit(1);
        }
    };

    let stdin = io::stdin();
    let stdout = io::stdout();
    let stderr = io::stderr();
    let result = moot_bridge::run_bridge(
        &config,
        BufReader::new(stdin.lock()),
        stdout.lock(),
        stderr.lock(),
    );
    if let Err(e) = result {
        eprintln!("moot-bridge error: {e}");
        std::process::exit(1);
    }
}

/// Returns the value following `--name`, or None if absent / no value follows.
fn option_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).map(|s| s.as_str())
}

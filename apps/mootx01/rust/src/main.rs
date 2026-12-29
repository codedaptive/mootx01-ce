//! mootx01 binary — thin shell over the library.
//!
//! All logic lives in mootx01_cli (parse, dispatch, commands) so tests
//! exercise the full path without spawning a process. This file only:
//! collects argv, resolves argv0- and stdin-based dispatch (see
//! cli::resolve_argv0_dispatch: a bare invocation on a pipe runs `serve`, on
//! a terminal prints usage), parses, dispatches, and maps results onto exit
//! codes per spec §5 (0 success, 1 operational failure, 64 usage).

use std::io::IsTerminal;
use std::process::ExitCode;

use mootx01_cli::cli::{self, Command};
use mootx01_cli::commands;
use mootx01_cli::exit;

fn main() -> ExitCode {
    onnx_runtime_lib::disable_telemetry_at_program_start();
    let argv0 = std::env::args().next().unwrap_or_else(|| "mootx01".to_string());
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let args = cli::resolve_argv0_dispatch(&argv0, &raw_args, !std::io::stdin().is_terminal());

    let command = match cli::parse(&args) {
        Ok(c) => c,
        Err(e) => {
            // Usage errors print to stderr and exit 64 (§5).
            eprintln!("{e}");
            return ExitCode::from(exit::USAGE);
        }
    };

    match command {
        Command::Version => {
            // The first line's format is pinned to Swift `versionDisplay`; the
            // following lines identify the product paths that select each converter.
            let hydration = genius_locus_kit::DISTILLATION_CONVERTER;
            let recall = aria_mcp::recall_distillation::CONVERTER;
            println!("{} ({})", mootx01_cli::CURRENT_VERSION, mootx01_cli::RELEASE_DATE);
            println!("converter hydration {} {}", hydration.id(), hydration.converter_version());
            println!("converter recall {} {}", recall.id(), recall.converter_version());
            ExitCode::from(exit::OK)
        }
        Command::Help => {
            println!("{}", cli::root_usage());
            ExitCode::from(exit::OK)
        }
        Command::HelpFor(sub) => {
            println!("{}", cli::subcommand_usage(sub));
            ExitCode::from(exit::OK)
        }
        other => commands::dispatch(other),
    }
}

use super::*;
use std::io;

pub fn run_enable(feature: &str, yes: bool, ingest_all: bool) -> ExitCode {
    match feature {
        "harness-memory" => {
            match harness_memory::enable(
                &crate::core::home_dir::home_dir(),
                yes,
                ingest_all,
                &harness_memory::LiveDaemon,
                &mut io::stdin().lock(),
                &mut io::stdout(),
                &mut io::stderr(),
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(harness_memory::EnableFailure::Refused) => ExitCode::FAILURE,
                Err(harness_memory::EnableFailure::Failed(e)) => {
                    eprintln!("Error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "memory-tool" => features_env_set("MOOTX01_MEMORY_TOOL", "1", "memory tool"),
        other => {
            eprintln!("Unknown feature: {other}");
            eprintln!("Available features: memory-tool, harness-memory");
            ExitCode::from(1)
        }
    }
}

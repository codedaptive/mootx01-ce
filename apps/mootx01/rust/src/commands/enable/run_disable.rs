use super::*;

pub fn run_disable(
    feature: &str,
    yes: bool,
    restore_all: bool,
    no_restore: bool,
) -> ExitCode {
    match feature {
        "harness-memory" => {
            match harness_memory::disable(
                &crate::core::home_dir::home_dir(),
                yes,
                restore_all,
                no_restore,
                &harness_memory::LiveDaemon,
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("Error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "memory-tool" => {
            features_env_set("MOOTX01_MEMORY_TOOL", "0", "memory tool")
        }
        other => {
            eprintln!("Unknown feature: {other}");
            eprintln!("Available features: memory-tool, harness-memory");
            ExitCode::from(1)
        }
    }
}

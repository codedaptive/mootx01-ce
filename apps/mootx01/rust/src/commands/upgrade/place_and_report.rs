use super::*;

/// Place the new binary. The install routine converges the machine around it
/// afterwards, in the new binary (`converge_after_install`), so plugin packages
/// come from the new binary's embedded bundle and the services restart after
/// the estate steps.
pub(super) fn place_and_report(src: &std::path::Path, home: &std::path::Path) -> ExitCode {
    match release::place_binary(src, home) {
        Ok(installed) => {
            println!("Installed: {}", installed.display());
            ExitCode::from(exit::OK)
        }
        Err(e) => {
            eprintln!("mootx01 upgrade: cannot place binary: {e}");
            ExitCode::from(exit::FAILURE)
        }
    }
}

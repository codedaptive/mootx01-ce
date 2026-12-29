use std::process::ExitCode;

use crate::exit;

/// A live daemon holds the estate and stats stores open (on Windows, open
/// handles also make the move fail). Refuse the data operation and tell the
/// user to stop it first, rather than yanking files out from under it.
pub(super) fn reject_if_daemon_alive(action: &str) -> Result<(), ExitCode> {
    let port = crate::core::daemon_client::resolved_port();
    if crate::core::daemon_client::alive(port) {
        eprintln!(
            "  ✗ The mootx01 daemon is running on port {port}; {action} needs it stopped.\n    Stop it (or uninstall) and re-run install."
        );
        return Err(ExitCode::from(exit::FAILURE));
    }
    Ok(())
}

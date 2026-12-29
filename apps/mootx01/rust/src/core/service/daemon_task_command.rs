//! The daemon's logon-task action.

use super::install_encode_threads::install_encode_threads;

/// The logon-task action for the daemon: (execute, argument). Always uses a
/// `cmd /c "set …&& …"` wrapper to bake `MOOTX01_VAULT` into the task since
/// Task Scheduler has no per-task environment block. `vault_on` governs
/// `MOOTX01_VAULT`: true → "1" (vault surface enabled), false → "0" (vault
/// surface hidden). The daemon finds its estate through the catalog in the
/// platform configuration directory; nothing about the estate travels in the
/// task.
pub fn daemon_task_command(binary_path: &str, vault_on: bool) -> (String, String) {
    let vault_val = if vault_on { "1" } else { "0" };
    let threads = install_encode_threads();
    // We always bake MOOTX01_VAULT and MOOTX01_ENCODE_THREADS so the daemon
    // starts with the right vault posture and encoder pace regardless of the
    // parent shell's environment.
    (
        "cmd.exe".to_string(),
        format!(
            "/c \"set MOOTX01_VAULT={vault_val}&& set MOOTX01_ENCODE_THREADS={threads}&& \"{binary_path}\" serve --http auto\""
        ),
    )
}

#[cfg(test)]
#[path = "daemon_task_command_tests.rs"]
mod tests;

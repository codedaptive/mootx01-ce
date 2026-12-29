//! Whether a per-user systemd is reachable.

use std::process::Command;

/// Whether a per-user systemd is reachable.
pub fn systemd_available() -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    Command::new("systemctl")
        .args(["--user", "is-system-running"])
        .output()
        .map(|o| {
            // Any answer (even "degraded") means the user manager exists;
            // total failure to talk to it means no systemd.
            o.status.success() || !o.stdout.is_empty()
        })
        .unwrap_or(false)
}

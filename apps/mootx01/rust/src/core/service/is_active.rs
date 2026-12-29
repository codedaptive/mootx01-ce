//! Whether a systemd unit is active.

use std::process::Command;

use super::systemd_available::systemd_available;

/// True when the unit is currently active. Estate encryption migration
/// keys "restart afterwards" on this, so a machine whose
/// daemon was not running does not get one started behind its back.
pub fn is_active(unit_name: &str) -> bool {
    systemd_available()
        && Command::new("systemctl")
            .args(["--user", "is-active", "--quiet", unit_name])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
}

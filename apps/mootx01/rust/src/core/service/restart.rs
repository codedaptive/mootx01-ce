//! Restarts a registered systemd unit.

use std::process::Command;

use super::systemd_available::systemd_available;

/// Restart a registered unit (upgrade path).
pub fn restart(unit_name: &str) -> Result<(), String> {
    if !systemd_available() {
        return Err("no per-user systemd on this host".into());
    }
    match Command::new("systemctl")
        .args(["--user", "restart", unit_name])
        .output()
    {
        Ok(o) if o.status.success() => Ok(()),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(e) => Err(e.to_string()),
    }
}

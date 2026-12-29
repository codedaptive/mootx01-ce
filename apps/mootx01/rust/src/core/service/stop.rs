//! Stops a systemd unit without disabling or removing it.

use std::process::Command;

use super::systemd_available::systemd_available;

/// Stop a registered unit WITHOUT disabling or removing it, so a later
/// `restart`/`start` brings it back from the same registration. Exists for
/// the estate encryption migration, which must run stop → clone → swap →
/// start; `restart()` (stop+start in one call) cannot express that, and
/// `unregister` would delete the unit the restart needs.
pub fn stop(unit_name: &str) -> Result<(), String> {
    if !systemd_available() {
        return Err("no per-user systemd on this host".into());
    }
    match Command::new("systemctl")
        .args(["--user", "stop", unit_name])
        .output()
    {
        Ok(o) if o.status.success() => Ok(()),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(e) => Err(e.to_string()),
    }
}

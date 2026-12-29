//! Stops, disables and removes a systemd unit.

use std::path::Path;
use std::process::Command;

use super::systemd_available::systemd_available;
use super::systemd_user_dir::systemd_user_dir;

/// Stop + disable + remove a unit. Quiet no-op when absent or no systemd.
pub fn unregister(home: &Path, unit_name: &str) -> Result<bool, String> {
    let unit_path = systemd_user_dir(home).join(unit_name);
    let existed = unit_path.exists();
    if systemd_available() {
        let _ = Command::new("systemctl")
            .args(["--user", "disable", "--now", unit_name])
            .output();
    }
    if existed {
        std::fs::remove_file(&unit_path).map_err(|e| e.to_string())?;
        if systemd_available() {
            let _ = Command::new("systemctl").args(["--user", "daemon-reload"]).output();
        }
    }
    Ok(existed)
}

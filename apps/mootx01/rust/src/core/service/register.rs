//! Writes, enables and starts a systemd unit.

use std::path::Path;
use std::process::Command;

use super::register_outcome::RegisterOutcome;
use super::systemd_available::systemd_available;
use super::systemd_user_dir::systemd_user_dir;

/// Write + enable + start a unit. Pure-write on non-systemd hosts is
/// replaced by manual instructions per §6.
pub fn register(home: &Path, unit_name: &str, unit_content: &str) -> RegisterOutcome {
    if !systemd_available() {
        return RegisterOutcome::ManualInstructions(format!(
            "No per-user systemd detected. To run the service manually, save this as \
             ~/.config/systemd/user/{unit_name} (or adapt to your init system):\n\n{unit_content}"
        ));
    }
    let dir = systemd_user_dir(home);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return RegisterOutcome::Failed(format!("cannot create {}: {e}", dir.display()));
    }
    let unit_path = dir.join(unit_name);
    if let Err(e) = std::fs::write(&unit_path, unit_content) {
        return RegisterOutcome::Failed(format!("cannot write {}: {e}", unit_path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Units may carry the mgr control token: keep them user-only.
        let _ = std::fs::set_permissions(&unit_path, std::fs::Permissions::from_mode(0o600));
    }

    for args in [
        vec!["--user", "daemon-reload"],
        vec!["--user", "enable", "--now", unit_name],
    ] {
        match Command::new("systemctl").args(&args).output() {
            Ok(o) if o.status.success() => {}
            Ok(o) => {
                return RegisterOutcome::Failed(format!(
                    "systemctl {} failed: {}",
                    args.join(" "),
                    String::from_utf8_lossy(&o.stderr).trim()
                ))
            }
            Err(e) => return RegisterOutcome::Failed(format!("cannot run systemctl: {e}")),
        }
    }
    // Best-effort: start without an open session.
    let _ = Command::new("loginctl").arg("enable-linger").output();
    RegisterOutcome::Registered(unit_path)
}

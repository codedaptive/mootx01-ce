//! Unlinks the staging temps `list_backup_temps` returned.

use std::path::PathBuf;

/// Unlink the temps that `list_backup_temps` returned, each by its own name.
/// `remove_file` removes the entry itself and never follows a link. A temp that
/// vanished since the listing is already gone, which is the outcome asked for.
pub(crate) fn unlink_backup_temps(temps: Vec<PathBuf>) -> Result<(), String> {
    for temp in temps {
        match std::fs::remove_file(temp) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("remove the key backup: {e}")),
        }
    }
    Ok(())
}

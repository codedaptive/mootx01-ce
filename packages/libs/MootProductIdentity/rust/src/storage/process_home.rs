// storage/process_home.rs — the process home directory.

use std::path::PathBuf;

/// The process home: `HOME` on non-Windows targets, `USERPROFILE` on
/// Windows, `.` when the variable is unset. The value is read as given;
/// nothing looks for a sandbox container.
pub fn process_home() -> PathBuf {
    #[cfg(target_os = "windows")]
    let value = std::env::var("USERPROFILE");
    #[cfg(not(target_os = "windows"))]
    let value = std::env::var("HOME");
    value.map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."))
}

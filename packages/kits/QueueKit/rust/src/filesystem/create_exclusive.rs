// create_exclusive: an O_CREAT | O_EXCL open, mode 0o600 on Unix.

use std::fs::{File, OpenOptions};
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

/// Opens `path` for exclusive write creation (O_CREAT | O_EXCL).
/// On Unix the file is created with mode 0o600 (owner read/write only) —
/// queue files carry encoded job payloads that may include sensitive content
/// from the estate. Restricting access to the owning process is defense in
/// depth. Windows has no equivalent octal permission model so the mode call
/// is omitted.
pub(super) fn create_exclusive(path: &Path) -> std::io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);
    opts.open(path)
}

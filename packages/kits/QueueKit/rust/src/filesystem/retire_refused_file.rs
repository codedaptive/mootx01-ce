// retire_refused_file: moves a refused job file to done/ and logs it (SPEC B-6).

use std::fs;
use std::path::Path;

use crate::refused_log;

use super::rename_no_replace;
#[cfg(test)]
use super::refused_move_hook;

/// Retire a refused file without aborting its drain. ENOENT is silent only
/// when the source is gone, as when another drainer already retired it.
pub(super) fn retire_refused_file(source: &Path, destination: &Path, name: &str) {
    #[cfg(test)]
    refused_move_hook::before_move(source);
    match rename_no_replace(source, destination) {
        Ok(()) => refused_log::write(&refused_log::refused_file_line(name)),
        Err(error) => {
            let errno = error.raw_os_error();
            // ENOENT = 2 on macOS/Linux. lstat checks the source entry itself,
            // not a symlink target; a missing done/ must not hide a refused file.
            // Only confirmed absence is silent; other inspection errors log
            // the move's errno without propagating an error or retrying.
            if errno == Some(2)
                && matches!(fs::symlink_metadata(source), Err(e) if e.raw_os_error() == Some(2))
            {
                return;
            }
            refused_log::write(&refused_log::refused_not_retired_line(name, errno));
        }
    }
}

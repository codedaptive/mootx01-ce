//! Creates an export destination exclusively.

use crate::{CreatedDestination, MigrationResult, created_file_is_source_family, sibling, sqlite_error, was_absent};
use std::path::Path;

/// Create `destination` exclusively and record which of its siblings are absent.
///
/// `create_new` is `O_CREAT | O_EXCL`, so a file that appeared after the
/// existence check is refused and never opened. On unix the mode is `0o644`
/// before the umask. Right after the create succeeds, the new file's identity is
/// compared with the source and its siblings (`created_file_is_source_family`).
/// A match means the destination is a spelling of a source file that step 4
/// could not see, so the file just created is removed and the call is refused as
/// `the destination is the source database`. The file is this call's own and
/// empty, so removing it loses nothing, unless another process opened the
/// source's `-wal` or `-journal` in the window between the create and the unlink
/// and adopted the empty file: SQLite opens those with `O_CREAT`, so it could.
/// That is the race the step-9 cleanup accepts too: another process acting
/// between the create and the unlink. The destination's siblings are then
/// checked, so the record is taken at the moment the destination came into
/// being. A sibling present by then was either older than the call or made by
/// another process; it is recorded as present and is never removed. The OS error
/// text can carry the path, so it is not passed on; the refusals name the cause
/// alone.
pub(crate) fn create_destination(source: &Path, destination: &Path) -> MigrationResult<CreatedDestination> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o644);
    }
    match options.open(destination) {
        Ok(file) => {
            let identity = created_file_is_source_family(source, &file);
            // The close result is deliberately not observed: the file is empty
            // and no bytes were written through this handle, so close(2) has no
            // deferred write error to report. The Swift port does the same.
            drop(file);
            match identity {
                Ok(false) => {}
                Ok(true) => {
                    let _ = std::fs::remove_file(destination);
                    return Err(sqlite_error(
                        "attach",
                        "the destination is the source database",
                    ));
                }
                Err(e) => {
                    let _ = std::fs::remove_file(destination);
                    return Err(e);
                }
            }
            Ok(CreatedDestination {
                wal_was_absent: was_absent(&sibling(destination, "-wal")),
                shm_was_absent: was_absent(&sibling(destination, "-shm")),
                journal_was_absent: was_absent(&sibling(destination, "-journal")),
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            Err(sqlite_error("attach", "the destination already exists"))
        }
        Err(_) => Err(sqlite_error(
            "attach",
            "the destination could not be created",
        )),
    }
}

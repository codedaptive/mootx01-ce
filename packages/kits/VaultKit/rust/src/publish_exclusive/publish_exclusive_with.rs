//! `publish_exclusive_with`, with its private `create_exclusive`, `target_exists` and `links_unsupported`.

use crate::error::VaultKitError;
use crate::stage_and_rename::stage_options;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// `publish_exclusive` over the given `link`, so a filesystem without hard
/// links can be stood in for.
///
/// A link refuses an existing target of any kind, so an entry at `path` is
/// `VaultKitError::ExportTargetExists` and nothing is written or replaced.
/// Where the filesystem has no hard links, `path` is created exclusively with
/// the stage's own options (owner-only and no-follow on unix) and `data`
/// written and synced into it; an entry there is again `ExportTargetExists`.
/// Any other link failure is `VaultKitError::Io`. Once `path` holds the data,
/// a failure to remove `stage` is ignored: the export is already published.
pub(crate) fn publish_exclusive_with(
    data: &[u8],
    stage: &Path,
    path: &Path,
    link: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), VaultKitError> {
    match link(stage, path) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(target_exists(path)),
        Err(error) if links_unsupported(&error) => create_exclusive(data, path)?,
        Err(error) => return Err(error.into()),
    }
    let _ = std::fs::remove_file(stage);
    Ok(())
}

/// Write `data` to a new file at `path`. A write or sync failure removes the
/// file this call created, so no partial export is left behind.
fn create_exclusive(data: &[u8], path: &Path) -> Result<(), VaultKitError> {
    let mut file = match stage_options().open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(target_exists(path)),
        Err(error) => return Err(error.into()),
    };
    let written = file.write_all(data).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = written {
        // The write already failed; a failed cleanup must not replace that error.
        let _ = std::fs::remove_file(path);
        return Err(error.into());
    }
    Ok(())
}

fn target_exists(path: &Path) -> VaultKitError {
    VaultKitError::ExportTargetExists(path.display().to_string())
}

/// Whether a link failure is taken to mean the filesystem cannot make hard
/// links at all. These are the codes a filesystem without hard links (FAT,
/// exFAT, some network mounts) typically answers with: EPERM, ENOTSUP,
/// EOPNOTSUPP or ENOSYS on unix; ERROR_INVALID_FUNCTION (1) or
/// ERROR_NOT_SUPPORTED (50) on Windows, and any `ErrorKind::Unsupported`. Each
/// is taken to mean no hard links, though EPERM has other causes too. No test
/// exercises the Windows codes; the one test covers `ErrorKind::Unsupported`,
/// on unix only.
fn links_unsupported(error: &std::io::Error) -> bool {
    error.kind() == ErrorKind::Unsupported
        || error.raw_os_error().is_some_and(|code| UNSUPPORTED_LINK_CODES.contains(&code))
}

#[cfg(unix)]
const UNSUPPORTED_LINK_CODES: &[i32] = &[libc::EPERM, libc::ENOTSUP, libc::EOPNOTSUPP, libc::ENOSYS];

#[cfg(windows)]
const UNSUPPORTED_LINK_CODES: &[i32] = &[1, 50];

#[cfg(not(any(unix, windows)))]
const UNSUPPORTED_LINK_CODES: &[i32] = &[];

//! `open_vault_root`: the vault root, opened as the first `VaultDir`.
//! One file: its three definitions are one symbol, one `cfg` arm per platform.

use crate::vault_dir::VaultDir;
use std::path::Path;

/// Opens the folder at `root` as a `VaultDir`.
///
/// Links in `root` itself are followed: the root is the caller's
/// configuration, and common roots sit under links (macOS temporary folders
/// under `/var`, a link to `/private/var`). Everything below the root is
/// opened through `open_vault_component`, which follows no link.
#[cfg(unix)]
pub(crate) fn open_vault_root(root: &Path) -> std::io::Result<VaultDir> {
    use std::os::unix::fs::OpenOptionsExt;
    // std adds O_CLOEXEC.
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY).open(root)?;
    Ok(VaultDir { fd: file.into() })
}

/// Opens the folder without `FILE_SHARE_DELETE`, so it cannot be renamed or
/// removed while held; a root that is not a folder fails at its listing or at
/// the first open under it. This arm cannot be built or tested on the macOS
/// machine this crate is developed on.
#[cfg(windows)]
pub(crate) fn open_vault_root(root: &Path) -> std::io::Result<VaultDir> {
    use std::os::windows::fs::OpenOptionsExt;
    let handle = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(VaultDir::FILE_FLAG_BACKUP_SEMANTICS)
        .share_mode(VaultDir::SHARE_READ_WRITE)
        .open(root)?;
    Ok(VaultDir { path: root.to_path_buf(), handle })
}

/// Holds the path: a root that is not a folder fails at its listing or at
/// the first open under it.
#[cfg(not(any(unix, windows)))]
pub(crate) fn open_vault_root(root: &Path) -> std::io::Result<VaultDir> {
    Ok(VaultDir { path: root.to_path_buf() })
}

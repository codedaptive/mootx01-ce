//! `open_vault_component`: the one no-follow open of a vault entry under an
//! open vault folder, shared by the import walk and the contained read. On
//! unix it holds the `unsafe` `openat` call: std opens only by path.
//! One file: its three definitions are one symbol, one `cfg` arm per platform.

use crate::vault_component::VaultComponent;
use crate::vault_component_kind::VaultComponentKind;
use crate::vault_dir::VaultDir;
use std::ffi::OsStr;
use std::io;

/// Opens the entry `name` under `parent` as `kind` without following a link.
///
/// A link, live or dangling, is `Link` and nothing is opened through it; an
/// entry of another type is `WrongType`; any other failure (a missing entry,
/// a socket, which fails the open) is the open's error. A file is opened
/// non-blocking, so a FIFO cannot hang the open; its type then makes it
/// `WrongType`.
///
/// unix: `openat` with `O_NOFOLLOW`. A file open that meets a link fails
/// with `ELOOP`. A folder open that fails with `ENOTDIR` or `ELOOP` is
/// classified by `fstatat` without following links (for a link under
/// `O_DIRECTORY | O_NOFOLLOW` macOS gives `ENOTDIR` here; other systems give
/// `ENOTDIR` or `ELOOP`); nothing is read through that classification.
#[cfg(unix)]
pub(crate) fn open_vault_component(
    parent: &VaultDir,
    name: &OsStr,
    kind: VaultComponentKind,
) -> io::Result<VaultComponent> {
    use crate::stat_vault_entry::stat_vault_entry;
    use std::ffi::CString;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;

    let c_name = CString::new(name.as_bytes())?;
    let flags = match kind {
        VaultComponentKind::Folder => libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        VaultComponentKind::File => libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
    };
    // SAFETY: the descriptor is borrowed from `parent`, open for the whole
    // call; `c_name` is a NUL-terminated string that outlives the call.
    let fd = unsafe { libc::openat(parent.fd.as_raw_fd(), c_name.as_ptr(), flags) };
    if fd < 0 {
        let error = io::Error::last_os_error();
        return match (kind, error.raw_os_error()) {
            (VaultComponentKind::File, Some(libc::ELOOP)) => Ok(VaultComponent::Link),
            (VaultComponentKind::Folder, Some(libc::ENOTDIR | libc::ELOOP)) => {
                let stat = stat_vault_entry(parent, name).map_err(|_| error)?;
                Ok(match stat.st_mode & libc::S_IFMT {
                    libc::S_IFLNK => VaultComponent::Link,
                    _ => VaultComponent::WrongType,
                })
            }
            _ => Err(error),
        };
    }
    // SAFETY: `openat` returned a new descriptor that nothing else owns.
    let owned = unsafe { OwnedFd::from_raw_fd(fd) };
    match kind {
        VaultComponentKind::Folder => Ok(VaultComponent::Folder(VaultDir { fd: owned })),
        VaultComponentKind::File => {
            let file = std::fs::File::from(owned);
            Ok(if file.metadata()?.is_file() { VaultComponent::File(file) } else { VaultComponent::WrongType })
        }
    }
}

/// Windows: the entry is opened as itself (`FILE_FLAG_OPEN_REPARSE_POINT`,
/// plus `FILE_FLAG_BACKUP_SEMANTICS` for a folder) without
/// `FILE_SHARE_DELETE`, so it cannot be renamed or removed while held. Its
/// metadata saying symlink (symlinks, junctions and mount points, as the
/// export-manifest lock's `WindowsMergeLockApi::is_link` decides; not every
/// reparse point) makes it `Link`; an open that fails on an entry whose
/// metadata says symlink is `Link` too. This arm cannot be built or tested on
/// the macOS machine this crate is developed on.
#[cfg(windows)]
pub(crate) fn open_vault_component(
    parent: &VaultDir,
    name: &OsStr,
    kind: VaultComponentKind,
) -> io::Result<VaultComponent> {
    use crate::windows_merge_lock_api::WindowsMergeLockApi;
    use std::os::windows::fs::OpenOptionsExt;

    let path = parent.path.join(name);
    let flags = match kind {
        VaultComponentKind::Folder => WindowsMergeLockApi::FILE_FLAG_OPEN_REPARSE_POINT | VaultDir::FILE_FLAG_BACKUP_SEMANTICS,
        VaultComponentKind::File => WindowsMergeLockApi::FILE_FLAG_OPEN_REPARSE_POINT,
    };
    let handle =
        match std::fs::OpenOptions::new().read(true).custom_flags(flags).share_mode(VaultDir::SHARE_READ_WRITE).open(&path) {
            Ok(handle) => handle,
            Err(_) if std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) => {
                return Ok(VaultComponent::Link);
            }
            Err(error) => return Err(error),
        };
    let file_type = handle.metadata()?.file_type();
    Ok(match kind {
        _ if file_type.is_symlink() => VaultComponent::Link,
        VaultComponentKind::Folder if file_type.is_dir() => VaultComponent::Folder(VaultDir { path, handle }),
        VaultComponentKind::File if file_type.is_file() => VaultComponent::File(handle),
        _ => VaultComponent::WrongType,
    })
}

/// Other platforms have no no-follow open: the entry's type is checked by
/// path, then the entry is opened by path. A link planted between the check
/// and the open is followed: the check narrows the window, it does not close
/// it.
#[cfg(not(any(unix, windows)))]
pub(crate) fn open_vault_component(
    parent: &VaultDir,
    name: &OsStr,
    kind: VaultComponentKind,
) -> io::Result<VaultComponent> {
    let path = parent.path.join(name);
    let file_type = std::fs::symlink_metadata(&path)?.file_type();
    Ok(match kind {
        _ if file_type.is_symlink() => VaultComponent::Link,
        VaultComponentKind::Folder if file_type.is_dir() => VaultComponent::Folder(VaultDir { path }),
        VaultComponentKind::File if file_type.is_file() => {
            let file = std::fs::File::open(&path)?;
            if file.metadata()?.is_file() { VaultComponent::File(file) } else { VaultComponent::WrongType }
        }
        _ => VaultComponent::WrongType,
    })
}

//! `read_contained_vault_file_after_open`: the contained vault-file read, with a hook between the open and the
//! checks on the handle. Its AdapterError texts after the lexical gate match Swift's `readContainedVaultFile`,
//! bar `FORBIDDEN_REFUSED` (no Swift twin; no input reaches it); non-UTF-8 gives Io `InvalidData`, Swift its own error.

use crate::error::VaultKitError;
use crate::folder_link_stays_inside::folder_link_stays_inside;
use crate::obsidian_adapter::contained_vault_path;
use crate::open_vault_component::open_vault_component;
use crate::open_vault_root::open_vault_root;
use crate::vault_component::VaultComponent;
use crate::vault_component_kind::VaultComponentKind;
use crate::vault_dir::VaultDir;
use std::ffi::OsStr;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path};

const SYMLINK_REFUSED: &str = "vault export path targets a symbolic link";
const NON_REGULAR_REFUSED: &str = "vault export path targets a non-regular file";
const CHANGED_REFUSED: &str = "vault export path changed while it was opened";
const OUTSIDE_REFUSED: &str = "vault export path resolves outside the vault root after symlink expansion";
const FOLDER_LINK_REFUSED: &str = "path contains a folder link";
const FORBIDDEN_REFUSED: &str = "vault-relative path contains a forbidden component";

/// Read the UTF-8 text of the vault-relative file `relative` under `vault_root`, calling `after_open` with the
/// file's path once it is open.
///
/// The path passes the lexical containment check, and a component that is not a plain name is refused. The root
/// is opened (links in `vault_root` itself followed), then each folder below it relative to its open parent
/// without following a link: a folder link is refused, the text saying whether it points inside; an entry that
/// is not a folder is the `ENOTDIR` io error (unix). The file is opened the same way: a link (live or dangling)
/// or a non-regular file is refused; a missing file gives the open's io error. After `after_open`, the path is
/// checked again from the root down: on unix each name under its held parent must still be the held folder or
/// file (device and inode), so a component swapped for a link is refused as resolving outside the root, and one
/// removed or replaced as changed. Off unix each component must stay under the root and is checked for a link by
/// path (on Windows the held folders and file cannot be renamed or removed). The bytes come from the open handle.
pub(crate) fn read_contained_vault_file_after_open(
    vault_root: &Path,
    relative: &str,
    after_open: &mut dyn FnMut(&Path),
) -> Result<String, VaultKitError> {
    let file_path = contained_vault_path(vault_root, relative)?;
    // The gate runs first; refusing here too means no prefix or root component is ever opened.
    let names: Vec<&OsStr> = Path::new(relative).components()
        .map(|part| if let Component::Normal(name) = part { Ok(name) } else { Err(refused(FORBIDDEN_REFUSED)) })
        .collect::<Result<_, _>>()?;
    let Some((last, middle)) = names.split_last() else { return Err(refused(NON_REGULAR_REFUSED)) };
    let mut folders = vec![open_vault_root(vault_root)?];
    for (depth, name) in middle.iter().enumerate() {
        match open_vault_component(&folders[depth], name, VaultComponentKind::Folder)? {
            VaultComponent::Folder(folder) => folders.push(folder),
            VaultComponent::Link => {
                let inside = folder_link_stays_inside(vault_root, &folders[0], &folders[depth], &middle[..depth], name);
                return Err(refused(if inside { FOLDER_LINK_REFUSED } else { OUTSIDE_REFUSED }));
            }
            VaultComponent::File(_) | VaultComponent::WrongType => return Err(not_a_folder().into()),
        }
    }
    let parent = &folders[folders.len() - 1];
    let mut file = match open_vault_component(parent, last, VaultComponentKind::File) {
        Ok(VaultComponent::File(file)) => file,
        Ok(VaultComponent::Link) => return Err(refused(SYMLINK_REFUSED)),
        Ok(VaultComponent::Folder(_) | VaultComponent::WrongType) => return Err(refused(NON_REGULAR_REFUSED)),
        Err(_) if is_other_type(parent, last) => return Err(refused(NON_REGULAR_REFUSED)),
        Err(error) => return Err(error.into()),
    };
    after_open(&file_path);
    ensure_unchanged(&folders, &names, &file)?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok(text)
}

fn refused(text: &str) -> VaultKitError {
    VaultKitError::AdapterError(text.to_owned())
}

/// The error a by-path open gives for a path through a non-folder.
#[cfg(unix)]
fn not_a_folder() -> std::io::Error {
    std::io::Error::from_raw_os_error(libc::ENOTDIR)
}

#[cfg(not(unix))]
fn not_a_folder() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::Other, "not a directory")
}

/// Whether `name` under `parent`, links not followed, exists and is neither a
/// regular file nor a link: a socket fails the open, so its type decides.
#[cfg(unix)]
fn is_other_type(parent: &VaultDir, name: &OsStr) -> bool {
    crate::stat_vault_entry::stat_vault_entry(parent, name)
        .is_ok_and(|stat| !matches!(stat.st_mode & libc::S_IFMT, libc::S_IFREG | libc::S_IFLNK))
}

#[cfg(not(unix))]
fn is_other_type(parent: &VaultDir, name: &OsStr) -> bool {
    std::fs::symlink_metadata(parent.path.join(name))
        .is_ok_and(|metadata| !metadata.is_file() && !metadata.file_type().is_symlink())
}

/// From the root down, each name under its held parent must still be the held folder or file: a link there
/// resolves outside, a failure or another (device, inode) means it changed.
#[cfg(unix)]
fn ensure_unchanged(folders: &[VaultDir], names: &[&OsStr], file: &File) -> Result<(), VaultKitError> {
    use crate::stat_vault_entry::stat_vault_entry;
    use std::os::unix::fs::MetadataExt;
    let file_metadata = file.metadata()?;
    for (index, (parent, name)) in folders.iter().zip(names).enumerate() {
        let at_name = stat_vault_entry(parent, name).map_err(|_| refused(CHANGED_REFUSED))?;
        if at_name.st_mode & libc::S_IFMT == libc::S_IFLNK {
            return Err(refused(OUTSIDE_REFUSED));
        }
        let held = match folders.get(index + 1) {
            Some(child) => identity(&stat_vault_entry(child, OsStr::new(".")).map_err(|_| refused(CHANGED_REFUSED))?),
            None => (file_metadata.dev(), file_metadata.ino()),
        };
        if identity(&at_name) != held {
            return Err(refused(CHANGED_REFUSED));
        }
    }
    Ok(())
}

/// (device, inode), widened to `u64` as std's `MetadataExt` widens them; their widths differ by platform.
#[cfg(unix)]
#[allow(clippy::unnecessary_cast)]
fn identity(stat: &libc::stat) -> (u64, u64) {
    (stat.st_dev as u64, stat.st_ino as u64)
}

/// std has no stable file index off unix, so nothing is compared by identity: on Windows the held folders and
/// file cannot be renamed or removed. Each pushed path must stay under the root (a push that replaces the buffer
/// is refused as outside) and is checked for a link; this cannot be built or tested on the macOS dev machine.
#[cfg(not(unix))]
fn ensure_unchanged(folders: &[VaultDir], names: &[&OsStr], _file: &File) -> Result<(), VaultKitError> {
    let mut path = folders[0].path.clone();
    for name in names {
        path.push(name);
        if !path.starts_with(&folders[0].path) {
            return Err(refused(OUTSIDE_REFUSED));
        }
        let metadata = std::fs::symlink_metadata(&path).map_err(|_| refused(CHANGED_REFUSED))?;
        if metadata.file_type().is_symlink() {
            return Err(refused(OUTSIDE_REFUSED));
        }
    }
    Ok(())
}

//! commands/restrict_private_files.rs — the two-phase owner-only restriction
//! the upgrade's owner-only pass runs over its private files and, where the
//! install key backup is a registry subkey, that subkey (S-568, S-570): every
//! target is opened and checked before any target is restricted.

use std::io;
use std::path::{Path, PathBuf};

use super::key_target::KeyTarget;
use super::owner_only_pass_error::OwnerOnlyPassError;
use super::target_refusal::TargetRefusal;
use super::upgrade_owner_only_private_files::OwnerOnlyFileFailure;

/// Opens each path with `open` and checks `key`, then restricts each opened
/// target with `restrict` and the key with its own `restrict`, so nothing
/// changes on any target unless every one passed its check.
///
/// Phase 1 takes the paths in order. A path that is not absolute or has a `.`
/// or `..` component is a `File` failure at that path (`InvalidInput`) and is
/// never opened. Otherwise `open` gives the target, and phase 2 restricts that
/// same opened value, so the file checked is the file written. A `Missing`
/// path is skipped; a `Redirected` one (a link, a placeholder or a redirected
/// path) is the `Redirected` refusal at that path, since restricting it would
/// change whatever it points to; `NotOwned` is `NotOwnedByRunner` and
/// `NoAccessLists` is `VolumeKeepsNoAccessLists` at that path; `Io` is a
/// `File` failure at that path. The key is checked after the files: an absent
/// key (`Ok(None)`) or `NotFound` skips it, `Ok(Some(false))` is
/// `NotOwnedByRunner` at its name, and any other error is a `File` failure at
/// its name. Every phase-1 failure and refusal returns before any target,
/// file or key, is restricted.
///
/// Phase 2 restricts the opened targets in order, then the key, stopping at
/// the first failure. A file's failure here, whatever its refusal, is a `File`
/// failure at that path (`TargetRefusal::into_io_error`), never a refusal:
/// earlier targets may already have changed, and a refusal says nothing was.
/// A key that vanished before its restriction (`NotFound`) is skipped.
#[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows pass restricts files"))]
pub(crate) fn restrict_private_files<T>(
    paths: &[PathBuf],
    key: Option<KeyTarget<'_>>,
    open: &mut dyn FnMut(&Path) -> Result<T, TargetRefusal>,
    restrict: &mut dyn FnMut(T) -> Result<(), TargetRefusal>,
) -> Result<(), OwnerOnlyPassError> {
    let opened = open_targets(paths, open)?;
    let key = match key {
        Some(key) => owned_key(key)?,
        None => None,
    };
    for (path, target) in opened {
        restrict(target).map_err(|refusal| failure(path, refusal.into_io_error()))?;
    }
    if let Some(key) = key {
        match (key.restrict)() {
            Err(source) if source.kind() != io::ErrorKind::NotFound => return Err(failure(&key.name, source)),
            _ => {}
        }
    }
    Ok(())
}

/// Phase 1 for the files: each opened target with its path, in order.
fn open_targets<'p, T>(
    paths: &'p [PathBuf],
    open: &mut dyn FnMut(&Path) -> Result<T, TargetRefusal>,
) -> Result<Vec<(&'p Path, T)>, OwnerOnlyPassError> {
    let mut opened = Vec::new();
    for path in paths {
        if !path.is_absolute() || has_dot_segment(path) {
            return Err(failure(path, io::Error::new(
                io::ErrorKind::InvalidInput,
                "owner-only access list: the path is not absolute or has a . or .. component",
            )));
        }
        match open(path) {
            Ok(target) => opened.push((path.as_path(), target)),
            Err(TargetRefusal::Missing) => {}
            Err(TargetRefusal::Redirected) => return Err(OwnerOnlyPassError::Redirected { path: path.clone() }),
            Err(TargetRefusal::NotOwned) => return Err(OwnerOnlyPassError::NotOwnedByRunner { path: path.clone() }),
            Err(TargetRefusal::NoAccessLists) =>
                return Err(OwnerOnlyPassError::VolumeKeepsNoAccessLists { path: path.clone() }),
            Err(TargetRefusal::Io(source)) => return Err(failure(path, source)),
        }
    }
    Ok(opened)
}

/// Whether `path`'s text has a `.` or `..` segment. Read from the text, not
/// `Path::components`, which drops a `.` that is not the first component.
fn has_dot_segment(path: &Path) -> bool {
    path.to_string_lossy().split(std::path::is_separator).any(|segment| segment == "." || segment == "..")
}

/// Phase 1 for the key: the key when the runner owns it, `None` when it is absent.
fn owned_key(key: KeyTarget<'_>) -> Result<Option<KeyTarget<'_>>, OwnerOnlyPassError> {
    match (key.owned_by_runner)() {
        Ok(Some(true)) => Ok(Some(key)),
        Ok(Some(false)) => Err(OwnerOnlyPassError::NotOwnedByRunner { path: key.name }),
        Ok(None) => Ok(None),
        Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(failure(&key.name, source)),
    }
}

fn failure(path: &Path, source: io::Error) -> OwnerOnlyPassError {
    OwnerOnlyPassError::File(OwnerOnlyFileFailure { path: path.to_path_buf(), source })
}

#[cfg(test)]
#[path = "restrict_private_files_tests.rs"]
mod tests;

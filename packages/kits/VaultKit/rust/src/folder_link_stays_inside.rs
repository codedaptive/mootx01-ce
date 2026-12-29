//! `folder_link_stays_inside`: whether a folder link met by the contained read
//! names a real folder inside the vault, decided from the link's own target
//! text.

use crate::open_vault_component::open_vault_component;
use crate::read_vault_link_target::read_vault_link_target;
use crate::vault_component::VaultComponent;
use crate::vault_component_kind::VaultComponentKind;
use crate::vault_dir::VaultDir;
use std::ffi::OsStr;
use std::path::{Component, Path};

/// Whether the link `name` under `parent` names a real folder inside the
/// vault. `root` is the open vault root and `parent_names` the vault-relative
/// names of `parent`. Nothing is opened through the link.
///
/// The target is read from the link itself; an unreadable, empty, over-long or
/// non-UTF-8 target is not inside. A relative target is taken from `parent`: `.` is skipped, a
/// leading `..` steps up one folder and is not inside when it would leave the
/// root, and a `..` after a name is not inside, since that name could itself
/// be a link. An absolute target is inside only when it holds no `..` anywhere
/// and starts with `vault_root` as given or canonicalized. The
/// resulting names are then opened one by one from `root`: each must be a real
/// folder; a link (a chain is never followed), anything else or a missing
/// entry is not inside. A target naming the root itself is inside.
pub(crate) fn folder_link_stays_inside(
    vault_root: &Path,
    root: &VaultDir,
    parent: &VaultDir,
    parent_names: &[&OsStr],
    name: &OsStr,
) -> bool {
    let Some(target) = read_vault_link_target(parent, name).filter(|target| target.to_str().is_some_and(|text| !text.is_empty())) else {
        return false;
    };
    let names = if target.is_absolute() { absolute_names(vault_root, &target) } else { relative_names(parent_names, &target) };
    names.is_some_and(|names| is_real_folder(root, &names))
}

/// The vault-relative names of a relative target read from under the folder
/// named by `parent_names`; `None` when it leaves the root or holds a `..`
/// after a name.
fn relative_names<'a>(parent_names: &[&'a OsStr], target: &'a Path) -> Option<Vec<&'a OsStr>> {
    let mut names = parent_names.to_vec();
    let mut named = false;
    for component in target.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if !named => {
                names.pop()?;
            }
            Component::Normal(part) => {
                named = true;
                names.push(part);
            }
            _ => return None,
        }
    }
    Some(names)
}

/// The vault-relative names of an absolute target, if it holds no `..` and
/// lies under `vault_root` as given or canonicalized.
fn absolute_names<'a>(vault_root: &Path, target: &'a Path) -> Option<Vec<&'a OsStr>> {
    if target.components().any(|component| component == Component::ParentDir) {
        return None;
    }
    let rest = match target.strip_prefix(vault_root) {
        Ok(rest) => rest,
        Err(_) => target.strip_prefix(std::fs::canonicalize(vault_root).ok()?).ok()?,
    };
    let mut names = Vec::new();
    for component in rest.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => names.push(part),
            _ => return None,
        }
    }
    Some(names)
}

/// Whether `names`, opened one by one from `root` without following links,
/// are all real folders.
fn is_real_folder(root: &VaultDir, names: &[&OsStr]) -> bool {
    let mut held: Option<VaultDir> = None;
    for name in names {
        match open_vault_component(held.as_ref().unwrap_or(root), name, VaultComponentKind::Folder) {
            Ok(VaultComponent::Folder(next)) => held = Some(next),
            _ => return false,
        }
    }
    true
}

use super::*;

/// Restricts the private files of the configuration directory, the given
/// estate directories and the product's install key backup
/// (`InstallKeyBackup::platform_default`: its folder and records, or its
/// registry subkey where that exists) to their owner, once every one is found
/// fit. The paths come from the catalog's normalised absolute record
/// directories and the configuration directory, and the pass refuses any path
/// that is not absolute or has a `.` or `..` component (S-585).
///
/// Each file is opened once (`persistence_kit::OwnerOnlyTarget::open`), and
/// that one handle carries it from the check to the write, so the file checked
/// is the file restricted. A file reached through a link, a junction (in a
/// middle folder too), a placeholder, a subst or mapped drive or an 8.3 short
/// name, or with more than one hard link, is the `Redirected` refusal, which
/// names the file and what clears it, with no retry advice; a missing file is
/// skipped. The backup folder is listed without following links
/// (`DirEntry::file_type`). A file another account owns is the
/// `NotOwnedByRunner` refusal; a file on a volume that keeps no access lists
/// (FAT, exFAT) is the `VolumeKeepsNoAccessLists` refusal, which renders as `refused: <path> is on a volume that keeps no
/// access lists (such as FAT or exFAT), so it cannot be made owner-only;
/// nothing was changed.` and names the move to NTFS or ReFS, with no retry
/// advice, since a rerun on the same volume cannot clear it. Every refusal
/// comes before any change. A backup location that cannot be resolved, or a
/// file that cannot be opened or restricted, is the returned owner cause.
#[cfg(windows)]
pub(crate) fn restrict_private_files_on_this_platform(
    config_dir: &Path,
    estate_dirs: &[PathBuf],
) -> Result<(), StepCause> {
    let backup = InstallKeyBackup::platform_default().map_err(StepCause::owner_display)?;
    let mut paths = private_file_paths(config_dir, estate_dirs);
    paths.extend(backup_paths(&backup, &mut list_folder).map_err(StepCause::owner_display)?);
    let run = |key: Option<KeyTarget<'_>>| restrict_private_files(
        &paths,
        key,
        &mut |p| persistence_kit::OwnerOnlyTarget::open(p).map_err(TargetRefusal::from),
        &mut |t: persistence_kit::OwnerOnlyTarget| t.restrict().map_err(TargetRefusal::from),
    );
    let result = match &backup {
        InstallKeyBackup::Registry { subkey } => run(Some(KeyTarget {
            name: PathBuf::from(format!("HKEY_CURRENT_USER\\{subkey}")),
            owned_by_runner: &mut || persistence_kit::current_user_key_owned_by_current_user(subkey),
            restrict: &mut || persistence_kit::restrict_current_user_key_to_owner(subkey),
        })),
        InstallKeyBackup::Directory(_) => run(None),
    };
    result.map_err(owner_only_pass_step_cause)
}

/// Each entry directly inside `folder`, with whether it is a regular file,
/// read lazily so `backup_paths` stops reading at its entry cap;
/// `DirEntry::file_type` does not follow links.
#[cfg(windows)]
fn list_folder(folder: &Path) -> io::Result<Box<dyn Iterator<Item = io::Result<(PathBuf, bool)>>>> {
    Ok(Box::new(std::fs::read_dir(folder)?.map(|entry| {
        let entry = entry?;
        Ok((entry.path(), entry.file_type()?.is_file()))
    })))
}

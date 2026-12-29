use super::*;

/// `db delete`. `data_dir` holds the tier-password sidecar; `backup` is where
/// the estate's install-key backup record lives; `identity_folder` holds its
/// signing key. `read_password` reads the owner's secret-tier password;
/// `confirm` is the typed confirmation, skipped by `--yes`; `report` receives
/// abort and success lines (stdout), and `warn` receives an unreadable-identity
/// warning (stderr). The confirmation prompt stays on stdout. Mounted estates
/// refuse before authentication. After authentication and confirmation,
/// directory and containment checks refuse unsafe paths, then a live-resident
/// check refuses before the manifest UUID read or any removal. The UUID is read
/// at `now_millis` without identity-store contact, and the identity key is
/// disposed of first. An unreadable UUID warns and skips that disposal; a
/// disposal error stops with everything else intact. Then estate entries, the
/// db key, the empty directory and the catalog record are removed in that order.
pub(super) fn delete(
    name: &str,
    yes: bool,
    data_dir: &Path,
    backup: &InstallKeyBackup,
    identity_folder: &Path,
    now_millis: i64,
    read_password: impl FnOnce(&str) -> io::Result<String>,
    confirm: impl FnOnce() -> bool,
    report: &mut dyn Write,
    warn: &mut dyn Write,
) -> Result<(), String> {
    let mut catalog = open_catalog()?;
    let Some(record) = catalog.record_named(name).cloned() else {
        return Err(format!("no estate named '{name}' is registered. Run `mootx01 db list`."));
    };
    if name == EstateCatalog::DEFAULT_NAME {
        return Err("cannot delete 'default' (use uninstall --purge).".to_string());
    }
    if catalog.active().name == name {
        return Err(format!("'{name}' is the active estate; run `mootx01 db open <other>` first."));
    }
    if catalog.is_mounted(name) {
        return Err(format!("'{name}' is mounted; run `mootx01 db unmount {name}` first."));
    }
    // Removing an estate is elevated, and elevated is the owner's
    // secret-tier password (ADR-025's UnlockAuthority on this port). It is
    // asked before the typed confirmation and before any file is touched;
    // `--yes` skips only the confirmation below, never this.
    unlock_authority::verify_owner(SensitivityTier::Secret, data_dir, read_password).map_err(|refusal| {
        match refusal {
            OwnerAuthError::NotConfigured(_) => format!(
                "cannot delete estate '{name}': deleting an estate requires the owner's secret-tier password, and this install has none set. Run `mootx01 db set-password secret` to set one."
            ),
            OwnerAuthError::WrongPassword => {
                format!("incorrect secret-tier password; estate '{name}' was not deleted.")
            }
            OwnerAuthError::Corrupt(why) | OwnerAuthError::Io(why) => {
                format!("cannot delete estate '{name}': {why}. Nothing was deleted.")
            }
        }
    })?;
    if !yes {
        println!(
            "Delete estate '{name}' at {} and all its data? This is irreversible.",
            record.directory.display()
        );
        if !confirm() {
            // Abort exits 0 (no error): the user made a deliberate choice.
            writeln!(report, "Aborted.")
                .map_err(|e| format!("could not report that deletion of estate '{name}' was aborted: {e}"))?;
            return Ok(());
        }
    }

    // The lexical estate directory must be a real directory before file
    // containment or the resident marker is checked. A link, a file or a missing
    // path is refused without removal. GLK's `verify_files_stay_inside` follows
    // as the containment backstop, then `estate.pid` in the checked directory
    // must name no live resident. A stale marker goes with the other entries.
    //
    // After those checks, read the UUID without identity-store contact and
    // dispose of the identity key before removing estate entries. An unreadable
    // UUID warns and skips disposal (a failed warning write refuses); a disposal
    // error leaves all intact. Entry-removal failures retain the db key; backup
    // unlink or root removal can fail after that key goes. The catalog record is
    // removed only after the helper succeeds; any failure retains that record.
    let directory: PathBuf = record.directory.components().collect();
    refuse_unless_estate_directory(&directory)
        .map_err(|e| format!("cannot delete estate '{name}': {e}"))?;
    EstateCatalog::verify_files_stay_inside(&record).map_err(|e| e.to_string())?;
    let pid_file = directory.join(EstateCatalogNames::PID);
    #[cfg(not(test))]
    let resident = super::super::serve::live_resident(&pid_file);
    #[cfg(test)]
    let resident = create_cleanup_hooks::live_resident(&pid_file);
    if let Some(resident) = resident {
        return Err(format!(
            "cannot delete estate '{name}': mootx01 process {} is serving it; stop that process and rerun; nothing was removed",
            resident.pid
        ));
    }
    match read_estate_id_for_delete(&record, backup, now_millis) {
        Ok(estate_id) => {
            genius_locus_kit::EstateCoordinator::dispose_estate_identity_key(estate_id, identity_folder)
                .map_err(|e| format!("could not remove identity key file for estate '{name}': {e}. The catalog record is kept; rerun `mootx01 db delete {name}` to finish the removal."))?;
        }
        Err(cause) => {
            writeln!(warn, "warning: could not read the identity of estate '{name}': {cause}; its signing key, if it has one, is left in '{}'", identity_folder.display())
                .map_err(|e| format!("could not report that the identity of estate '{name}' could not be read: {e}"))?;
        }
    }
    remove_estate_files_then_key(&directory, backup)
        .map_err(|e| format!("cannot delete estate '{name}': {e}"))?;
    catalog.remove(name).map_err(|e| e.to_string())?;
    writeln!(report, "Estate '{name}' deleted.")
        .map_err(|e| format!("estate '{name}' was deleted, but its report could not be written: {e}"))?;
    Ok(())
}

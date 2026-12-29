// One function of 157 lines (163 with its doc comment), kept whole under the small-files conversion's no-logic-change rule.
use super::*;

/// `db create`. `data_dir` is the configuration directory holding the
/// tier-password sidecar; `resolve_backup` gives the install key's backup
/// location and is called only when this create provides a key, which is the
/// encrypted case; `tiers` says how its passwords are settled; `notices`
/// receives the restored-key notice and the sealed-tier notice (stderr in
/// production).
pub(super) fn create(
    value: &str,
    no_encrypt: bool,
    now_millis: i64,
    data_dir: &Path,
    resolve_backup: impl FnOnce() -> Result<InstallKeyBackup, String>,
    tiers: TierEntry<'_>,
    notices: &mut dyn Write,
) -> Result<(), String> {
    let mut catalog = open_catalog()?;
    let matched = catalog.registered_record_selecting(value).map_err(|e| e.to_string())?;
    let selector = EstateSelector::parse(value).map_err(|e| e.to_string())?;
    let registered = selector.path.is_none();
    let record = matched.cloned().unwrap_or_else(|| record_for(&catalog, &selector));
    let dir = record.directory.clone();
    let shown = dir.display();

    // Read-only pre-encryption orphan guard. The owner's registered lookup
    // supplies the matched record unchanged; only an unmatched selector uses a
    // candidate. The guard stays before the duplicate refusal, the directory
    // check and estate writes, so an aside beside an absent or zero-length
    // canonical file is reported as interrupted encryption rather than hidden
    // by either refusal. It passes at once when the canonical file is non-empty.
    persistence_kit::check_pre_encryption_orphan(&record.database_path()).map_err(|e| e.to_string())?;

    if matched.is_some() || (registered && catalog.record_named(&record.name).is_some()) {
        return Err(format!("an estate named '{}' is already registered", record.name));
    }
    // Only a registered estate, owned by this machine, may be encrypted with a
    // key this machine keeps. An unregistered estate is plaintext by definition.
    if !registered && !no_encrypt {
        return Err(format!(
            "'{shown}' would be an unregistered estate, and only a registered estate can be encrypted. Pass --no-encrypt, or create it by name and register it."
        ));
    }
    EstateCatalog::refuse_inside_install_tree(&dir).map_err(|e| e.to_string())?;
    if dir.exists() {
        return Err(format!("'{shown}' already exists; delete it or choose another name"));
    }
    // The backup location is needed only to provide a key, which only the
    // encrypted path does. A plaintext create provides none, so it never asks
    // for the location and runs with no home directory. The encrypted path
    // resolves it before the estate directory is made: a missing location (K-9)
    // refuses with no estate directory, key or backup record created. The
    // catalog selection above can create a missing estatecatalog.json or run
    // initial adoption; those effects precede the create-specific checks.
    let backup = if no_encrypt { None } else { Some(resolve_backup()?) };
    // Passwords are settled before the estate directory is made, so a refused
    // entry creates no estate directory, key or backup record.
    let tier_plan = settle_tiers(data_dir, tiers)?;

    // The estate directory is made first. The key comes next and the manifest
    // after it: minting a key is refused over a directory whose manifest
    // already records an encrypted estate, so the manifest cannot come first.
    std::fs::create_dir_all(&dir).map_err(|e| format!("could not create '{shown}': {e}"))?;
    // Attempt estate cleanup on any later failure. A successfully provided minted
    // key selects guarded cleanup: non-key entries first, then the key and backup,
    // then the empty directory. Directory refusal or non-key removal failure keeps
    // that key and backup; a later backup-unlink or root-removal failure may occur
    // after the key is gone. Other key origins and plaintext use recursive directory
    // removal without touching backup records. Only completed cleanup reports
    // "Nothing was created"; otherwise the original error includes the cleanup
    // failure. Install-wide catalog and saved-password writes are not rolled back.
    let created_key = Cell::new(false);
    let fail_closed = |error: String| -> String {
        let cleanup = match (created_key.get(), backup.as_ref()) {
            // `created_key` is set only after a backup was resolved, so the key
            // branch always has one. Otherwise the directory is deleted with its
            // contents, a restored key file among them, and no backup record is
            // touched.
            (true, Some(backup)) => remove_estate_files_then_key(&dir, backup),
            _ => {
                let remove_directory = || std::fs::remove_dir_all(&dir)
                    .map_err(|e| format!("could not remove '{shown}': {e}"));
                #[cfg(test)]
                { create_cleanup_hooks::before_remove_directory(&dir).and_then(|()| remove_directory()) }
                #[cfg(not(test))]
                { remove_directory() }
            },
        };
        match cleanup {
            Ok(()) => format!(
                "could not prepare estate '{}': {error}. Nothing was created. Use --no-encrypt to create an unencrypted estate.",
                record.name
            ),
            Err(remaining) => format!(
                "could not prepare estate '{}': {error}. Cleanup did not finish: {remaining}",
                record.name
            ),
        }
    };
    let mut key_origin = None;
    if let Some(backup) = &backup {
        let provided = provide_install_key(&record.database_path(), None, backup)
            .map_err(|e| fail_closed(e.to_string()))?;
        created_key.set(matches!(provided.origin, KeyOrigin::Minted));
        key_origin = Some(provided.origin);
    }

    // The manifest then records the posture: encrypted when a key was provided
    // above, plaintext otherwise. The database is provisioned after it, so its
    // first open uses that posture.
    let manifest = EstateManifest::new(
        &record.name,
        composite_schema_version(),
        EstateFormatVersion::CURRENT,
        if no_encrypt { EstateManifestEncryption::Plaintext } else { EstateManifestEncryption::Encrypted },
        iso8601_utc(now_millis),
    );
    #[cfg(test)]
    create_cleanup_hooks::before_manifest_write(&record).map_err(fail_closed)?;
    EstateCatalog::write_manifest(&manifest, &record).map_err(|e| fail_closed(e.to_string()))?;

    provision_database(&record, now_millis, backup.as_ref()).map_err(fail_closed)?;

    // The entered passwords are written once the estate exists and before it
    // is registered, so a failed write still unwinds through fail_closed. A
    // register failure after this point attempts estate cleanup but keeps the
    // saved passwords: they belong to the install, not to the estate.
    if let Some(hashes) = &tier_plan.to_save {
        sensitivity_hashes::save(data_dir, hashes)
            .map_err(|e| fail_closed(format!("could not save the tier passwords: {e}")))?;
    }

    if registered {
        catalog
            .register(&record.name, &dir, EstateBackend::Sqlite)
            .map_err(|e| fail_closed(e.to_string()))?;
    }

    let posture = if no_encrypt { "UNENCRYPTED, --no-encrypt" } else { "encrypted at rest" };
    println!("Created estate '{}' at {shown} ({posture}).", record.name);
    if no_encrypt {
        println!("  Run `mootx01 upgrade` at any time to encrypt it.");
    }
    if registered {
        println!("Run `mootx01 db open {}` to make it the active estate.", record.name);
    } else {
        println!("Unregistered: attach it with `--db {shown}`, or `mootx01 db register {shown}`.");
    }
    // Written only after create and any requested registration succeed. Earlier
    // failures attempt cleanup and emit no success notice, whether cleanup
    // finishes or leaves a remainder.
    if let Some(notice) = key_origin.and_then(key_restored_notice) {
        let _ = write!(notices, "{notice}");
    }
    if let Some(notice) = tier_plan.notice {
        let _ = writeln!(notices, "{notice}");
    }
    Ok(())
}

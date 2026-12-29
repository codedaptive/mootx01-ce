use super::*;
use genius_locus_kit::EstateOpenPostureKeyOrigin;

pub(crate) fn provide_install_key(
    database: &Path,
    manifest: Option<EstateManifestEncryption>,
    backup: &InstallKeyBackup,
) -> Result<ProvidedKey, Box<dyn std::error::Error>> {
    // Every caller gates key provision on registration: create requires --no-encrypt
    // for transient records, and install and upgrade check the record kind directly.
    let (key, source) = EstateOpenPosture::provide_new_estate_key(database, true, manifest, Some(backup))?;
    let origin = match source {
        EstateOpenPostureKeyOrigin::Minted => KeyOrigin::Minted,
        EstateOpenPostureKeyOrigin::Existing => KeyOrigin::Loaded(InstallKeySource::KeyFile),
        EstateOpenPostureKeyOrigin::RecreatedFromBackup => KeyOrigin::Loaded(InstallKeySource::RecreatedFromBackup),
        EstateOpenPostureKeyOrigin::RestoredFromBackup => {
            let directory = database.parent().unwrap_or_else(|| Path::new(""));
            persistence_kit::repair_install_key(directory, backup, &key).map_err(|e| format!(
                "db.key could not be replaced with the key from the key backup. If db.key cannot be read, make it readable by its owner; otherwise move db.key aside. Then run the command again. Cause: {e}"
            ))?;
            KeyOrigin::Loaded(InstallKeySource::RestoredFromBackup)
        }
    };
    Ok(ProvidedKey { key, origin })
}

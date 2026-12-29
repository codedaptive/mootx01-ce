// EstateOpenPosture::provide_new_estate_key: the key for a registered new estate.

use std::path::Path;

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::InstallKeyBackup;
use persistence_kit::create_install_key;
use persistence_kit::estate_migration::MigrationError;
use persistence_kit::load_install_key;

use crate::estate_catalog::EstateCatalogNames;
use crate::estate_catalog::EstateManifestEncryption;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKeyOrigin;

impl EstateOpenPosture {
    pub(super) const TRANSIENT_KEY_REFUSAL: &'static str =
        "transient estates carry no key; only a registered estate may be encrypted";

    /// Load, restore or mint the key for a registered new estate and return the key
    /// bytes with their origin, so the caller builds the open's config from this one read.
    /// Use the supplied declaration: rereading a renamed record's manifest under its
    /// directory name would refuse it. Off returns `EstateEncryptionOff` before custody.
    ///
    /// A transient record declaring encryption refuses before any key or backup read.
    /// Try loading first so a usable backup can restore the key. If loading reports an
    /// unrecoverable key and both the key path and the identified directory backup record
    /// are absent, an encrypted declaration returns `EncryptedManifestWithoutKey` before
    /// the mint scan. An occupied or uninspectable backup record does not count as absent.
    /// `create_install_key` still applies its side-by-side estate checks; a refusal
    /// beside an encrypted estate maps to `InstallKeyRefusedBesideEncryptedEstate`.
    /// Returns `Minted` only when this call creates the first key.
    pub fn provide_new_estate_key(database: &Path, registered: bool, manifest: Option<EstateManifestEncryption>, backup: Option<&InstallKeyBackup>) -> Result<(Vec<u8>, EstateOpenPostureKeyOrigin), EstateOpenPostureError> {
        if manifest == Some(EstateManifestEncryption::Off) {
            return Err(EstateOpenPostureError::EstateEncryptionOff { database: database.to_path_buf() });
        }
        if manifest == Some(EstateManifestEncryption::Plaintext) {
            return Err(EstateOpenPostureError::PlaintextDeclared { database: database.to_path_buf() });
        }
        let directory = database.parent().unwrap_or_else(|| Path::new(""));
        let key = directory.join(INSTALL_KEY_FILE);
        if !registered && manifest == Some(EstateManifestEncryption::Encrypted) {
            return Err(EstateOpenPostureError::EncryptedEstateKeyMissing {
                database: database.to_path_buf(), key, detail: Self::TRANSIENT_KEY_REFUSAL.to_string(),
            });
        }
        let map_error = |e: MigrationError| match &e {
            MigrationError::InstallKeyMissingForEncryptedEstate { estate, .. } =>
                EstateOpenPostureError::InstallKeyRefusedBesideEncryptedEstate {
                    key: key.clone(), estate: estate.clone(), detail: e.to_string(),
                },
            _ => EstateOpenPostureError::KeyFileUnavailable { key: key.clone(), detail: e.to_string() },
        };
        let backup = Self::backup_location(backup).map_err(&map_error)?;
        match load_install_key(directory, &backup) {
            Ok(loaded) => Ok((loaded.key, Self::key_origin_of(loaded.source))),
            Err(MigrationError::InstallKeyUnrecoverable { backup: location, .. }) if !Self::key_path_occupied(&key) => {
                // The refusal needs this directory's backup record to be
                // absent. The error names that record as display text, so its
                // path is derived from `backup` (`unrecoverable_record_path`) and
                // inspected without following links. Anything there, even a
                // dangling link, is custody that `create_install_key` must report
                // as `InstallKeyExists`, not overwrite; a path that cannot be
                // inspected counts as occupied too. A location that cannot be
                // derived proves nothing and falls through as well. No key is
                // minted there either: the R-78 scan refuses beside this
                // encrypted manifest, or refuses because it cannot read it.
                //
                // Only a `Directory` backup is inspected, and it is the only
                // variant on the Rust port's targets: `Registry` is
                // `#[cfg(windows)]` in EstateEncryption. Under `Registry`,
                // `create_install_key` decides. A present record refuses as
                // `InstallKeyExists`. An absent one reaches the R-78 scan, which
                // refuses beside this manifest as
                // `InstallKeyRefusedBesideEncryptedEstate`, or as
                // `KeyFileUnavailable` for a manifest over the scan's size limit.
                if manifest == Some(EstateManifestEncryption::Encrypted)
                    && Self::unrecoverable_record_path(&backup, &location)
                        .is_some_and(|record| !Self::key_path_occupied(&record))
                {
                    return Err(EstateOpenPostureError::EncryptedManifestWithoutKey {
                        database: database.to_path_buf(), manifest: directory.join(EstateCatalogNames::MANIFEST),
                    });
                }
                create_install_key(directory, &backup).map(|key| (key, EstateOpenPostureKeyOrigin::Minted)).map_err(map_error)
            }
            Err(e) => Err(map_error(e)),
        }
    }
}

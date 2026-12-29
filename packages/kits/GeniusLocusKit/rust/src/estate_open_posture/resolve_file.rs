// EstateOpenPosture::resolve_file: the posture decision for a database file.

use std::path::Path;

use persistence_kit::EstateEncryptionConfig;
use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::InstallKeyBackup;
use persistence_kit::check_pre_encryption_orphan;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::MigrationError;
use persistence_kit::estate_migration::detect_estate_file_state;

use crate::estate_catalog::EstateCatalog;
use crate::estate_catalog::EstateManifestEncryption;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKeyOrigin;
use super::EstateOpenPostureKind;

impl EstateOpenPosture {
    /// Resolve the file's posture, opening configuration and effective declaration.
    pub fn resolve_file(database: &Path, registered: bool, manifest: Option<EstateManifestEncryption>, backup: Option<&InstallKeyBackup>) -> Result<(Self, EstateEncryptionConfig, Option<EstateManifestEncryption>), EstateOpenPostureError> {
        Self::resolve_file_with_key_origin(database, registered, manifest, backup).map(|(posture, config, _, declaration)| (posture, config, declaration))
    }

    /// Resolve a file and also report how its key was obtained, if one was needed.
    pub fn resolve_file_with_key_origin(database: &Path, registered: bool, manifest: Option<EstateManifestEncryption>, backup: Option<&InstallKeyBackup>) -> Result<(Self, EstateEncryptionConfig, Option<EstateOpenPostureKeyOrigin>, Option<EstateManifestEncryption>), EstateOpenPostureError> {
        Self::refuse_unopenable_file(database)?;
        let (declared, directory_off) = match manifest {
            Some(EstateManifestEncryption::Off) => (manifest, false),
            Some(_) => (manifest, Self::directory_declares_off(database)),
            None => (Self::directory_manifest_encryption(database)?, false),
        };
        Self::resolve_declared_file(database, registered, declared, directory_off, backup)
            .map(|(posture, config, origin)| (posture, config, origin, declared))
    }

    /// Reject unsafe paths and orphaned migrations before reading the declaration.
    pub(super) fn refuse_unopenable_file(database: &Path) -> Result<(), EstateOpenPostureError> {
        if Self::is_empty_file_with_other_links(database) {
            return Err(EstateOpenPostureError::EstateFileHasOtherLinks { database: database.to_path_buf() });
        }
        if let Err(MigrationError::PreEncryptionOrphan { recovery }) = check_pre_encryption_orphan(database) {
            return Err(EstateOpenPostureError::PreEncryptionOrphan { database: database.to_path_buf(), recovery });
        }
        let directory = database.parent().unwrap_or_else(|| Path::new(""));
        if matches!(detect_estate_file_state(database), EstateFileState::Absent | EstateFileState::Empty) {
            EstateCatalog::refuse_inside_install_tree(directory).map_err(EstateOpenPostureError::NewEstateRefused)?;
        }
        Ok(())
    }

    /// The decision for a file `refuse_unopenable_file` accepted, under a declaration already
    /// read (`None`: the estate declares nothing). This function reads no manifest itself; only
    /// its first-key mint reads the directory's `estate.json` (`create_install_key`, R-78 scan).
    ///
    /// `directory_off` says the directory's manifest declares off while
    /// `manifest` says otherwise: `manifest` still decides the posture, and
    /// every key call is refused. The record form passes false, since its
    /// `manifest` is that file's own declaration.
    pub(super) fn resolve_declared_file(database: &Path, registered: bool, manifest: Option<EstateManifestEncryption>, directory_off: bool, backup: Option<&InstallKeyBackup>) -> Result<(Self, EstateEncryptionConfig, Option<EstateOpenPostureKeyOrigin>), EstateOpenPostureError> {
        // Use one classification for the declaration gate and both open paths.
        let file = detect_estate_file_state(database);
        if let (EstateFileState::Ciphertext, Some(declared @ (EstateManifestEncryption::Plaintext | EstateManifestEncryption::Off))) = (file, manifest) {
            return Err(EstateOpenPostureError::DeclarationContradictsEncryptedFile {
                database: database.to_path_buf(), declared,
            });
        }
        if manifest == Some(EstateManifestEncryption::Off) {
            return Ok((EstateOpenPosture { kind: EstateOpenPostureKind::Off, encryption_pending: false }, EstateEncryptionConfig::off(), None));
        }
        let directory = database.parent().unwrap_or_else(|| Path::new(""));
        let key = directory.join(INSTALL_KEY_FILE);
        let key_path_occupied = Self::key_path_occupied(&key);
        let may_be_pending = registered && manifest != Some(EstateManifestEncryption::Plaintext);
        let load_existing_key = || Self::load_existing_key(directory, backup).map_err(|e| match e {
            MigrationError::InstallKeyUnrecoverable { .. } => EstateOpenPostureError::EncryptedEstateKeyMissing {
                database: database.to_path_buf(), key: key.clone(), detail: e.to_string(),
            },
            other => EstateOpenPostureError::KeyFileUnavailable { key: key.clone(), detail: other.to_string() },
        });
        #[cfg(feature = "harness-keyfile")]
        {
            if key_path_occupied && !directory_off {
                let (kind, encryption_pending) = match file {
                    EstateFileState::Plaintext => (EstateOpenPostureKind::ExistingPlaintext, may_be_pending),
                    EstateFileState::Ciphertext => (EstateOpenPostureKind::ExistingEncrypted, false),
                    EstateFileState::Absent | EstateFileState::Empty if manifest == Some(EstateManifestEncryption::Plaintext) => (EstateOpenPostureKind::NewPlaintextDeclared, false),
                    EstateFileState::Absent | EstateFileState::Empty => (EstateOpenPostureKind::NewEncrypted, false),
                };
                let posture = EstateOpenPosture { kind, encryption_pending };
                if posture.is_plaintext() {
                    return Ok((posture, EstateEncryptionConfig::plaintext(), None));
                }
                let (key_bytes, origin) = load_existing_key()?;
                return Ok((posture, EstateEncryptionConfig::full_database_with_key(key_bytes), Some(origin)));
            }
        }
        Ok(match file {
            EstateFileState::Plaintext => (EstateOpenPosture {
                kind: EstateOpenPostureKind::ExistingPlaintext,
                encryption_pending: may_be_pending && key_path_occupied,
            }, EstateEncryptionConfig::plaintext(), None),
            EstateFileState::Ciphertext => {
                if !registered {
                    return Err(EstateOpenPostureError::EncryptedEstateKeyMissing {
                        database: database.to_path_buf(), key,
                        detail: Self::TRANSIENT_KEY_REFUSAL.to_string(),
                    });
                }
                if directory_off {
                    return Err(EstateOpenPostureError::EncryptedEstateKeyMissing {
                        database: database.to_path_buf(), key,
                        detail: EstateOpenPostureError::EstateEncryptionOff { database: database.to_path_buf() }.to_string(),
                    });
                }
                let (key_bytes, origin) = load_existing_key()?;
                (EstateOpenPosture { kind: EstateOpenPostureKind::ExistingEncrypted, encryption_pending: false },
                 EstateEncryptionConfig::full_database_with_key(key_bytes), Some(origin))
            }
            EstateFileState::Absent | EstateFileState::Empty => {
                if !registered || manifest == Some(EstateManifestEncryption::Plaintext) {
                    (EstateOpenPosture { kind: EstateOpenPostureKind::NewPlaintextDeclared, encryption_pending: false },
                     EstateEncryptionConfig::plaintext(), None)
                } else {
                    std::fs::create_dir_all(directory).map_err(|e| EstateOpenPostureError::KeyFileUnavailable {
                        key: key.clone(), detail: e.to_string(),
                    })?;
                    let key_declaration = if directory_off { Some(EstateManifestEncryption::Off) } else { manifest };
                    let (key_bytes, origin) = Self::provide_new_estate_key(database, registered, key_declaration, backup)?;
                    (EstateOpenPosture { kind: EstateOpenPostureKind::NewEncrypted, encryption_pending: false },
                     EstateEncryptionConfig::full_database_with_key(key_bytes), Some(origin))
                }
            }
        })
    }
}

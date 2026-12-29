// EstateOpenPostureError: why no posture could be decided, and its text.

use crate::estate_catalog::EstateManifestEncryption;
use std::fmt;
use std::path::PathBuf;

use persistence_kit::estate_migration::MigrationError;

/// Why no posture could be decided. Every case is fail-closed: the caller
/// aborts and never opens plaintext by mistake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstateOpenPostureError {
    /// The manifest says plaintext or off but the database is ciphertext.
    DeclarationContradictsEncryptedFile { database: PathBuf, declared: EstateManifestEncryption },
    /// The database is encrypted but its key could not be loaded or restored
    /// from its backup (`detail` is the library's fix-it text), or the estate
    /// is transient and so may hold no key, or the `estate.json` in the
    /// database's directory declares encryption off (`detail` says so).
    EncryptedEstateKeyMissing { database: PathBuf, key: PathBuf, detail: String },
    /// The key could not be loaded, restored or created for another reason:
    /// an occupied key path, an unusable backup, a backup mismatch, or a key
    /// directory that cannot be created. `detail` is the library's text as
    /// given. A new estate refused beside an encrypted estate is not this
    /// case; it is `EncryptedManifestWithoutKey` or
    /// `InstallKeyRefusedBesideEncryptedEstate`.
    KeyFileUnavailable { key: PathBuf, detail: String },
    /// The "encrypted manifest without a key" discriminator: a registered NEW
    /// estate (absent or empty database file) whose own manifest is present and
    /// declares encryption, with nothing at the key path and no backup to restore.
    /// Transient key requests with this declaration refuse as `EncryptedEstateKeyMissing`.
    /// The other-links and orphan checks precede key handling. Nothing is written.
    ///
    /// Only an absent directory backup record counts as no backup. A usable record
    /// restores the key (R-79). A damaged, foreign or linked record is occupied:
    /// `create_install_key` refuses to overwrite it, yielding `KeyFileUnavailable`.
    /// The path comes from the backup directory, not lossy display text. Failure
    /// to inspect it also yields `KeyFileUnavailable`.
    ///
    /// With a Windows registry backup, `create_install_key` decides. An existing
    /// record refuses with `InstallKeyExists`; otherwise the R-78 scan refuses
    /// on the first blocking entry, possibly a sibling ciphertext. A manifest
    /// over the scan's 65,536-byte limit yields `KeyFileUnavailable`.
    EncryptedManifestWithoutKey { database: PathBuf, manifest: PathBuf },
    /// The estate's manifest, or the `estate.json` in the database's own directory,
    /// records encryption off, so the key call refuses before any key is loaded,
    /// restored or created.
    EstateEncryptionOff { database: PathBuf },
    PlaintextDeclared { database: PathBuf },
    /// A registered NEW estate whose own directory already holds an encrypted
    /// estate (R-78). `create_install_key` refuses to mint a first key there,
    /// so no key is minted, no backup record is written, and the estate file
    /// is not created. The own manifest's encrypted declaration is checked
    /// independently before minting when neither key nor backup record exists;
    /// that refusal is `EncryptedManifestWithoutKey`. `key` is the key path
    /// beside the database, `estate` is the bare name of the blocking entry
    /// the scan found, and `detail` is EstateEncryption's R-78 fix-it text, which
    /// that library owns; Display writes `detail` as given. The Swift port has
    /// no twin for other blocking entries: its mint
    /// (`KeychainKeyStore.createFirstKey()`) runs no directory scan, so it
    /// cannot refuse them this way (R-102 point 1).
    InstallKeyRefusedBesideEncryptedEstate { key: PathBuf, estate: String, detail: String },
    /// The database is a zero-length regular file with more than one link:
    /// another name reaches the same file (R-55, EstateEncryption Caller
    /// duty 9). Refused before any key is loaded, restored or created, for
    /// every record kind; the file and the key are left as they are.
    EstateFileHasOtherLinks { database: PathBuf },
    /// The database file is absent or zero-length, and the `<estate>.pre-encryption`
    /// aside that a failed swap leaves sits beside it, so the aside is the only copy
    /// of the estate (R-93, T13, EstateEncryption Caller duty 12). Refused before any key is
    /// loaded, restored or created, for every record kind, harness builds
    /// included; nothing is written and no new estate is created at the canonical
    /// path. `recovery` is the aside's path text as EstateEncryption gives it
    /// (`Path::display`, unescaped).
    PreEncryptionOrphan { database: PathBuf, recovery: String },
    /// The record's backend keeps no database file (PostgreSQL); there is no
    /// file posture to resolve.
    BackendHasNoDatabaseFile { name: String, backend: String },
    /// The `estate.json` of the record, or of the database's own directory, or
    /// the files beside it, failed the catalog's manifest gate. Carries the
    /// catalog's refusal; the open does not proceed on a guessed declaration.
    ManifestRefused(crate::estate_catalog::EstateCatalogError),
    NewEstateRefused(crate::estate_catalog::EstateCatalogError),
}

impl fmt::Display for EstateOpenPostureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeclarationContradictsEncryptedFile { database, declared } => write!(
                f,
                "the estate file at {} is encrypted, but its manifest declares {}. Nothing was opened, created or written. \
                 Run mootx01 upgrade to record the estate's encrypted posture in its manifest.",
                database.display(), match declared {
                    EstateManifestEncryption::Plaintext => "plaintext",
                    EstateManifestEncryption::Off => "off",
                    EstateManifestEncryption::Encrypted => "encrypted",
                }
            ),
            Self::EncryptedEstateKeyMissing { database, key, detail } => write!(
                f,
                "the estate at {} is encrypted and cannot be opened with a key from {}: {}. \
                 Refusing to continue: opening it without the correct key would fail, and \
                 minting a new key would not decrypt it.",
                // The library's fix-it ends in a full stop; the sentence adds its own.
                database.display(), key.display(), detail.trim_end_matches('.')
            ),
            Self::KeyFileUnavailable { key, detail } =>
                write!(f, "cannot prepare the estate encryption key at {}: {detail}", key.display()),
            Self::EncryptedManifestWithoutKey { database, manifest } => write!(
                f,
                "the estate at {} cannot be opened: its manifest {} declares it encrypted, \
                 but its database file holds no data and no key was ever made for it. \
                 An estate left this way was created manifest-first, before its key. \
                 MOOTx01 will not make a key for an estate whose manifest already declares encryption. \
                 The estate holds no data: remove it and create it again.",
                database.display(), manifest.display()
            ),
            Self::EstateEncryptionOff { database } => write!(
                f,
                "the estate at {} records encryption off: it has no key, and none is read, made or restored for it",
                database.display()
            ),
            Self::PlaintextDeclared { database } => write!(
                f,
                "the estate at {} declares plaintext in its estate.json: it has no key, and none is made for it",
                database.display()
            ),
            // The R-78 fix-it text is EstateEncryption's wording; it is printed as given.
            Self::InstallKeyRefusedBesideEncryptedEstate { detail, .. } => f.write_str(detail),
            // Swift's `EstateOpenPosture.Error.estateFileHasOtherLinks` words
            // this sentence identically.
            Self::EstateFileHasOtherLinks { database } => write!(
                f,
                "the estate file at {} has other links: it is empty and another name reaches the same file. \
                 Refusing to open it as a new estate, because its contents would also reach that other name. \
                 Remove the other links or the empty file, then open again.",
                database.display()
            ),
            // EstateEncryption owns the R-93 wording and recovery path.
            Self::PreEncryptionOrphan { recovery, .. } =>
                write!(f, "{}", MigrationError::PreEncryptionOrphan { recovery: recovery.clone() }),
            Self::BackendHasNoDatabaseFile { name, backend } =>
                write!(f, "estate '{name}' runs on {backend}, which keeps no database file; nothing to resolve"),
            Self::ManifestRefused(underlying) =>
                write!(f, "estate manifest refused before the open posture could be decided: {underlying}"),
            Self::NewEstateRefused(underlying) => write!(f, "{underlying}"),
        }
    }
}

impl std::error::Error for EstateOpenPostureError {}

// EstateOpenPosture key custody helpers: the key path, link count, backup
// location and existing-key load.

use std::path::Path;
use std::path::PathBuf;

use persistence_kit::InstallKeyBackup;
use persistence_kit::InstallKeySource;
use persistence_kit::estate_migration::MigrationError;
use persistence_kit::load_install_key;

use super::EstateOpenPosture;
use super::EstateOpenPostureKeyOrigin;

impl EstateOpenPosture {
    /// True when anything (a file, a link, a directory) is at the key path, or
    /// the path cannot be inspected. A path that cannot be inspected counts as
    /// occupied, so it goes to `load_install_key`, which reports the real state
    /// (§ 8.2), and never licenses a create. The same test PersistenceKit's
    /// SQLite open applies, so the two agree on "a key exists".
    pub(super) fn key_path_occupied(key: &Path) -> bool {
        match std::fs::symlink_metadata(key) {
            Ok(_) => true,
            Err(e) => e.kind() != std::io::ErrorKind::NotFound,
        }
    }

    /// True when `lstat` on the path itself (a link is not followed) says a
    /// regular file of length zero with more than one link: the file
    /// EstateEncryption classifies `Ciphertext` under R-55 rather than `Empty`.
    /// A path that cannot be inspected answers false and is left to the
    /// classifier, which calls it `Ciphertext` and so never a new estate.
    /// Unix only; Windows std has no stable link count (`number_of_links` is
    /// unstable), the same exception EstateEncryption documents.
    pub(super) fn is_empty_file_with_other_links(database: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            match std::fs::symlink_metadata(database) {
                Ok(m) => m.file_type().is_file() && m.len() == 0 && m.nlink() > 1,
                Err(_) => false,
            }
        }
        #[cfg(not(unix))]
        {
            let _ = database;
            false
        }
    }

    /// The backup location given, or the platform default.
    pub(super) fn backup_location(backup: Option<&InstallKeyBackup>) -> Result<InstallKeyBackup, MigrationError> {
        match backup {
            Some(b) => Ok(b.clone()),
            None => InstallKeyBackup::platform_default(),
        }
    }

    /// The origin a loaded key reports, in this module's terms. `KeyFile` is a
    /// key already held and read as it stood, so `Existing`.
    pub(super) fn key_origin_of(source: InstallKeySource) -> EstateOpenPostureKeyOrigin {
        match source {
            InstallKeySource::KeyFile => EstateOpenPostureKeyOrigin::Existing,
            InstallKeySource::RecreatedFromBackup => EstateOpenPostureKeyOrigin::RecreatedFromBackup,
            InstallKeySource::RestoredFromBackup => EstateOpenPostureKeyOrigin::RestoredFromBackup,
        }
    }

    pub(super) fn load_existing_key(directory: &Path, backup: Option<&InstallKeyBackup>) -> Result<(Vec<u8>, EstateOpenPostureKeyOrigin), MigrationError> {
        let backup = Self::backup_location(backup)?;
        load_install_key(directory, &backup).map(|loaded| (loaded.key, Self::key_origin_of(loaded.source)))
    }

    /// The exact path of the backup record an `InstallKeyUnrecoverable` error
    /// names, for a `Directory` backup. The error carries that location only as
    /// `Path::display` text, which replaces bytes that are not UTF-8 with
    /// U+FFFD. A path rebuilt from the text would name a different entry when
    /// the backup folder's path is not UTF-8, and a damaged record there would
    /// read as absent. So the folder is the `PathBuf` this module resolved and
    /// gave `load_install_key`, and only the record name comes from the text:
    /// its final component, which EstateEncryption makes 16 lowercase hex
    /// digits (ASCII, so `display` leaves it as it is). The pair is accepted
    /// only when it displays as exactly the error's text, which shows it is the
    /// entry the error named.
    ///
    /// `None` for text that is not a record in this folder. Also `None` for a
    /// backup that is not a `Directory`, a variant that exists only on Windows.
    /// A caller given `None` must not treat the record as absent.
    pub(super) fn unrecoverable_record_path(backup: &InstallKeyBackup, location: &str) -> Option<PathBuf> {
        // EstateEncryption compiles `Registry` on Windows only, so on every
        // Rust-port target this pattern cannot fail.
        #[allow(irrefutable_let_patterns)]
        let InstallKeyBackup::Directory(folder) = backup else { return None };
        let record = folder.join(Path::new(location).file_name()?);
        (record.display().to_string() == location).then_some(record)
    }
}

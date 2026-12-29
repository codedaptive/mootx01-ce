// `obtain_directory_key`: rule K, the one key step of the host start and the admin create.

use std::path::Path;

use persistence_kit::estate_migration::MigrationError;
use persistence_kit::{
    create_install_key, install_key_path, load_install_key, InstallKeyBackup, InstallKeySource,
};

use super::reason_after_refused_create::reason_after_refused_create;

/// Obtain the estates directory's install key, the one key step of both the host start and the
/// admin create. `create_allowed` is true when the posture is encrypted.
///
/// The key loads first (R-12). The key is created only when `create_allowed` is true, the load
/// is `InstallKeyUnrecoverable`, and nothing at all is at the key path (R-36, K-2). Outcomes:
///   - `Ok(Some(key))`: a usable key file, or one recreated from its backup record (R-79, with
///     one stderr line), or a first key created now.
///   - `Ok(None)`: `create_allowed` is false, the load was unrecoverable and nothing is at the
///     key path. There is no key and none was made; a plaintext posture runs without one.
///   - `Err(reason)`: everything else. A key file that is present but unusable (R-12), an
///     occupied key path, a backup record that is unusable, a directory that holds an encrypted
///     estate (R-78), and a load that restored from the backup because the file is unusable.
///     Nothing at the key path is replaced. The custody writes this step reaches (the key file
///     and the backup record) are made by EstateEncryption and are not atomic: a failed or
///     raced write while creating a key, recreating one from its backup, or backing one up can
///     leave a key file (partial or complete) in place, and the next start or create reports
///     its state with the library's fix-it. A refusal never creates the estate file or its
///     manifest (the caller creates those only after this step). A raced create is described
///     at `reason_after_refused_create`.
///     `reason` is a PersistenceKit custody error's own text, not re-worded, for every
///     outcome but one: the refusal of a load that restored from the backup has no custody
///     error behind it, so its text is written here.
///
/// A load that restores from the backup because the key file is unusable is refused: the estate
/// openers each resolve `<estates-dir>/db.key` themselves, so the file would stay broken and
/// they would read that file, not the restored key. The unusable file is left as found.
pub(crate) fn obtain_directory_key(
    estates_dir: &Path,
    backup: &InstallKeyBackup,
    create_allowed: bool,
) -> Result<Option<Vec<u8>>, String> {
    match load_install_key(estates_dir, backup) {
        Ok(loaded) => {
            if loaded.source == InstallKeySource::RestoredFromBackup {
                return Err(format!(
                    "the estate key file {} cannot be read, so estates here cannot be \
                     opened, although a good backup exists in {backup:?}. MOOTx01 will \
                     not use an unreadable key file and will not replace it. \
                     Move or repair {}, then try again: the backup restores a missing \
                     key file.",
                    install_key_path(estates_dir).display(),
                    install_key_path(estates_dir).display(),
                ));
            }
            // A recreate from the backup prints one stderr line; a usable file prints nothing.
            if loaded.source == InstallKeySource::RecreatedFromBackup {
                eprintln!(
                    "moot-mgr: restored the estate key file {} from its existing backup in {backup:?}",
                    install_key_path(estates_dir).display()
                );
            }
            Ok(Some(loaded.key))
        }
        Err(unrecoverable @ MigrationError::InstallKeyUnrecoverable { .. }) => {
            // Only a NotFound lstat counts as nothing at the key path, and only then may a
            // key be created. Any other inspection failure, and any entry that is there (a
            // file the load could not use, a link, a directory), fails with the load's own
            // error. Nothing there is replaced.
            let key_path = install_key_path(estates_dir);
            match std::fs::symlink_metadata(&key_path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    if !create_allowed {
                        return Ok(None);
                    }
                    match create_install_key(estates_dir, backup) {
                        Ok(key) => Ok(Some(key)),
                        Err(create) => Err(reason_after_refused_create(
                            create,
                            &key_path.display().to_string(),
                            unrecoverable,
                        )),
                    }
                }
                _ => Err(unrecoverable.to_string()),
            }
        }
        Err(other) => Err(other.to_string()),
    }
}

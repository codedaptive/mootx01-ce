// `reason_after_refused_create`: the reason `obtain_directory_key` reports when the load was
// unrecoverable and the create that followed refused.

use persistence_kit::estate_migration::MigrationError;

/// Choose the reason reported when the install key load was unrecoverable and the create that
/// followed refused. `key_path` is the key file's path as the create names it.
///
/// The create refuses with `InstallKeyExists` for two different reasons, and the path it names
/// says which. A key file that appeared between the load and the create names the key path;
/// that is the true cause and the create's text is kept, and the create had written nothing.
/// A backup record in the way names the record; the create's text ("an install key already
/// exists ... never replaces an existing key") would send the user looking for a key that is
/// not there, so the load's fix-it text, which says that no new key will be made and names the
/// record, is reported instead. A record the create finds in its own check (step 2) refuses
/// before anything is written. A record that appears after that check, before the create
/// writes its own record, is refused after the key file was written. That is one of the
/// raced custody writes that can leave a key file (`obtain_directory_key`): the key file
/// stays, the call that raced reports the load's unrecoverable text although a key file now
/// exists, and the next start or create reports its state with the library's fix-it.
///
/// Every other create error is reported as the create's own. That includes
/// `InstallKeyMissingForEncryptedEstate` (R-78): the create refuses a directory that holds an
/// encrypted estate before it writes anything, and its text names the key path, the backup
/// record and the estate, so the user is told how to restore the key rather than that a key
/// already exists.
pub(super) fn reason_after_refused_create(
    create: MigrationError,
    key_path: &str,
    unrecoverable: MigrationError,
) -> String {
    match &create {
        MigrationError::InstallKeyExists { path } if path.as_str() != key_path => {
            unrecoverable.to_string()
        }
        _ => create.to_string(),
    }
}

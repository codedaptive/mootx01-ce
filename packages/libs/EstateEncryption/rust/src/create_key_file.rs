//! Writes a new key file atomically with the production staging and publish.

use crate::{create_key_file_with, stage_temp, MigrationResult};
use std::path::Path;

/// Write `key` as a NEW key file in `directory` (creating the directory if it
/// is missing), atomically: `db.key` names either nothing or the complete key,
/// never a short one, with no exception (SPEC § 8.2). Where the key directory
/// cannot hold a hard link there is no fallback: the create refuses with
/// `InstallKeyUnavailable` and the `key_links_unsupported` phrase, and nothing
/// is written at `db.key`. An entry that appears between the caller's `lstat` and the
/// publish is classified and reported, never replaced. See
/// `create_key_file_seamed` for the steps and every outcome; production stages
/// with `stage_temp` and publishes with `std::fs::hard_link`.
///
/// Stale-temp decision (SPEC § 8): a `.db.key.create-*` temp left by a crash,
/// before the publish or between the link and the unlink (then a second hard link
/// to the key), is not swept and is never read by load, read or create.
/// `remove_install_key`'s R-45 check reports it as `InstallKeyDirectoryInUse`
/// naming it, as it does a stale `.db.key.repair-*`; deleting it by hand clears
/// the refusal.
pub(crate) fn create_key_file(directory: &Path, key: &[u8]) -> MigrationResult<()> {
    create_key_file_with(directory, key, stage_temp, |temp, path| {
        std::fs::hard_link(temp, path)
    })
}

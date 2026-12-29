//! `install_key_path_occupied`: whether something is at an estate directory's install key path.

use std::path::Path;

use super::install_key_path;

/// Whether something is at the install key path of the estate in `directory`.
///
/// Inspects `install_key_path(directory)` (`<directory>/db.key`) with
/// `symlink_metadata` (lstat): a symbolic link at `db.key` is not followed.
///
/// - Anything there (a regular file, a symbolic link including a dangling one,
///   a directory, any other entry): `true`.
/// - Nothing there (`NotFound`): `false`.
/// - Any other error (the path cannot be inspected, for example a parent
///   without search permission): `true`, so the open goes on to
///   `load_install_key`, which reports the real state, rather than creating a
///   plaintext estate beside a key it could not see.
///
/// This is the rule the open itself uses: `decide_file_key` sets the pending
/// flag on a plaintext file from it, and `new_database_key` chooses keyed or
/// plaintext for an absent or empty file from it. A caller that asks before an
/// open gets the answer the open would reach.
///
/// `directory` is the estate's directory. It is not normalised: a relative
/// path resolves against the current directory, and an empty path behaves as
/// `.` (the directory `decide_file_key` uses for a database path with an empty
/// parent). The answer is a snapshot of the file system at the moment of the
/// call; an entry created or removed afterwards is not reflected.
///
/// This is not EstateEncryption's `MigrationError::InstallKeyPathOccupied`
/// (K-3), the error install key custody returns for a link, directory or other
/// non-regular entry at the key path. This function reports presence and never
/// fails.
pub fn install_key_path_occupied(directory: &Path) -> bool {
    match std::fs::symlink_metadata(install_key_path(directory)) {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

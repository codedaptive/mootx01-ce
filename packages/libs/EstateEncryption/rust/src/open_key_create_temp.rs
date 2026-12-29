//! Creates the staging temp of a key-file create, with its attempt bound.

use crate::{getrandom_bytes, owner_only_file};
use std::path::{Path, PathBuf};

/// Attempts at a free staging-temp name in `create_key_file_with`. The suffix is
/// 64 random bits, so a collision is not expected; the bound keeps a fault in the
/// random source from looping forever. Exhaustion is a staging failure
/// (`InstallKeyUnavailable`, `create: <os>`), never `InstallKeyExists`: the name
/// that was taken is the temp's, not the key path's.
const KEY_CREATE_TEMP_ATTEMPTS: u32 = 8;

/// Create the staging temp for a key-file create in `directory`, named
/// `.db.key.create-<16 lowercase hex>` from the OS CSPRNG, and return its path
/// and open handle. The open is `O_CREAT|O_EXCL` (`create_new`), so an entry of
/// any kind already at the name fails the open and is never followed or
/// truncated (`owner_only_file::create_new_unpinned`): on unix with mode 0600
/// and `O_NOFOLLOW`; on Windows with an access list naming only the process's
/// user given at creation, with inheritance off, and no reparse point
/// followed. A list that cannot be given (a call before the create fails, or
/// the folder's volume keeps no access lists) fails the open and creates
/// nothing; on Windows the open of the containing folder fails with the OS
/// error as is. An `AlreadyExists` draws a new name, up to
/// `KEY_CREATE_TEMP_ATTEMPTS` names in all; the last `AlreadyExists`, and every
/// other error, is returned.
///
/// The leading dot keeps the temp out of the key path's name: load, read and
/// create only ever open `db.key`, so a temp a crash leaves is never read as a
/// key. The caller then pins it owner-only (`owner_only_file::pin_owner_only`)
/// before the bytes are written.
pub(crate) fn open_key_create_temp(directory: &Path) -> std::io::Result<(PathBuf, std::fs::File)> {
    let mut attempts_left = KEY_CREATE_TEMP_ATTEMPTS;
    loop {
        let mut random = [0_u8; 8];
        getrandom_bytes(&mut random).map_err(std::io::Error::other)?;
        let temp = directory.join(format!(".db.key.create-{:016x}", u64::from_be_bytes(random)));
        match owner_only_file::create_new_unpinned(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && attempts_left > 1 => {
                attempts_left -= 1;
            }
            Err(e) => return Err(e),
        }
    }
}

//! The volume access-list decision, on the file-system flags alone: plain
//! arithmetic, so it is unit-tested on every platform; only Windows builds use
//! it.

use std::io;

/// `FILE_PERSISTENT_ACLS` in the file-system flags `GetVolumeInformation`
/// (and `GetVolumeInformationByHandleW`) report: the volume keeps access lists.
pub(crate) const FILE_PERSISTENT_ACLS: u32 = 0x0000_0008;

/// Ok if `flags` has `FILE_PERSISTENT_ACLS`; otherwise the refusal every
/// owner-only form gives on a volume that would drop the list (FAT, exFAT):
/// `ErrorKind::Unsupported`, "owner-only access list: the volume keeps no
/// access lists".
pub(crate) fn require_persistent_acls_flag(flags: u32) -> io::Result<()> {
    if flags & FILE_PERSISTENT_ACLS == 0 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "owner-only access list: the volume keeps no access lists",
        ));
    }
    Ok(())
}

//! `VaultDir`'s Windows open flags, shared by `open_vault_root` and
//! `open_vault_component`.

use crate::vault_dir::VaultDir;

impl VaultDir {
    /// winbase.h: open a folder (`CreateFileW` refuses one without it).
    pub(crate) const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    /// winnt.h `FILE_SHARE_READ | FILE_SHARE_WRITE`, without
    /// `FILE_SHARE_DELETE`: while the handle is open, nobody renames or
    /// removes what it names.
    pub(crate) const SHARE_READ_WRITE: u32 = 0x1 | 0x2;
}

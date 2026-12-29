//! Where the backup copy of an install key lives.

use std::path::PathBuf;

/// Where the backup copy of an install key lives (K-5). `Registry` exists on
/// Windows only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallKeyBackup {
    /// A folder holding one record file per key directory. Created 0700; a
    /// folder that grants any group or other permission is refused, because a
    /// backup anyone else can read is a second copy of the key for them too.
    Directory(PathBuf),
    /// A `HKEY_CURRENT_USER` subkey holding one `REG_BINARY` value per key
    /// directory. A subkey this crate creates is given, at creation, an access
    /// list naming only the process's user (S-570), the registry's equivalent
    /// of the 0700 folder; registry values carry no list of their own. An
    /// existing subkey is used with the list it has.
    #[cfg(windows)]
    Registry {
        subkey: String,
    },
}

mod platform_default;
mod platform_default_for;

//! `VaultComponent`: what `open_vault_component` found at one vault entry.

use crate::vault_dir::VaultDir;

/// The result of opening one entry under an open vault folder.
pub(crate) enum VaultComponent {
    /// A real folder, open.
    Folder(VaultDir),
    /// A regular file, open for reading.
    File(std::fs::File),
    /// A symbolic link (on Windows also a junction or mount point), live or
    /// dangling. It was not followed.
    Link,
    /// Something other than the kind asked for, and not a link.
    WrongType,
}

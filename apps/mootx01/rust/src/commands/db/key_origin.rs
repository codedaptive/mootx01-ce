use super::*;

/// Where the install key `provide_install_key` returned came from. `Minted` is a
/// key this call created with its backup record. `Loaded` is a key that was
/// already there or was restored from a backup record, and carries the
/// `InstallKeySource` that `load_install_key` reported for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyOrigin {
    /// This call ran `create_install_key` and it succeeded.
    Minted,
    /// The key was loaded; the source says whether it came from `db.key` or the backup.
    Loaded(InstallKeySource),
}

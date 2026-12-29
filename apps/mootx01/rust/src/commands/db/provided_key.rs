use super::*;

/// What `provide_install_key` returns: the key, and where it came from.
pub(crate) struct ProvidedKey {
    /// The 32-byte install key for the estate directory.
    pub(crate) key: Vec<u8>,
    /// `Minted` only when this call ran `create_install_key` and it succeeded. A
    /// key that was loaded, or restored from a backup record already on file, is
    /// `Loaded`. The caller did not make that record, so the caller's cleanup must
    /// not remove it.
    pub(crate) origin: KeyOrigin,
}

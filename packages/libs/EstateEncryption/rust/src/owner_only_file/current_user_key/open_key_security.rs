//! What the restrict reads and writes on its one opened `HKEY_CURRENT_USER`
//! key, as a trait so `restrict_open_key`'s order is tested on every host
//! with a fake key; the Windows key (`windows/open_registry_key`) is the one
//! production conformer.

use std::io;

/// The three calls the restrict makes on one opened key, each on that key
/// alone so no name is looked up again.
pub(crate) trait OpenKeySecurity {
    /// Whether the opened key is itself a registry link (its
    /// `SymbolicLinkValue` is a `REG_LINK`).
    fn is_link(&self) -> io::Result<bool>;
    /// Whether the key's owner is the user the process runs as.
    fn owner_is_current_user(&self) -> io::Result<bool>;
    /// Set the key's owner to that user and its access list to the protected
    /// owner-only list.
    fn set_owner_only(&self) -> io::Result<()>;
}

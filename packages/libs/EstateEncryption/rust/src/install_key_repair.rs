//! The outcome of a successful `repair_install_key`.

/// Outcome of a successful `repair_install_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKeyRepair {
    /// A readable regular key file of the wrong length was replaced by renaming a
    /// staged file over it.
    Replaced,
    /// An absent key file was recreated from its backup.
    Recreated,
    /// The key file already matched its backup and was left untouched.
    Unchanged,
}

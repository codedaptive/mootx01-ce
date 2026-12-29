//! The SDDL text of an owner-only security descriptor, the one string the
//! Windows key file, key folder and registry backup subkey are given. Plain
//! text, so it is unit-tested on every platform; only Windows builds use it.

/// The SDDL for the user `sid`: owner the user, and a protected access list
/// (`P`: no inherited entries) with one allow entry granting the user `rights`
/// (`FA` for a file or folder, `KA` for a registry key) with the entry flags
/// `ace_flags` (`OICI` for a folder, so its new children get the same entry),
/// and no one else anything.
pub(crate) fn owner_only_sddl(sid: &str, rights: &str, ace_flags: &str) -> String {
    format!("O:{sid}D:P(A;{ace_flags};{rights};;;{sid})")
}

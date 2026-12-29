//! `read_contained_vault_file`: read one vault note's text without following a
//! path out of the vault.

use crate::error::VaultKitError;
use crate::read_contained_vault_file_after_open::read_contained_vault_file_after_open;
use std::path::Path;

/// Read the UTF-8 text of the vault-relative file `relative` under `vault_root`.
///
/// The path passes the lexical containment check, then each folder and the
/// file are opened under their open parent without following a link: a link
/// anywhere below the root, or a non-regular file, is refused with
/// `AdapterError`. The path is checked again from the root down after the
/// open (on unix, each name must still be the held folder or file) and the
/// text is read from the open handle. A missing file gives the open's io error.
pub(crate) fn read_contained_vault_file(
    vault_root: &Path,
    relative: &str,
) -> Result<String, VaultKitError> {
    read_contained_vault_file_after_open(vault_root, relative, &mut |_| {})
}

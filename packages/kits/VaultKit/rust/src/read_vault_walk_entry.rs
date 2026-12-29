//! `read_vault_walk_entry`: the import walk's read of one selected note under
//! its open folder, which skips a link or a non-regular file found at the open.

use crate::error::VaultKitError;
use crate::open_vault_component::open_vault_component;
use crate::vault_component::VaultComponent;
use crate::vault_component_kind::VaultComponentKind;
use crate::vault_dir::VaultDir;
use std::ffi::OsStr;
use std::io::Read;

/// Reads the note `name` under the open folder `parent` as text, or
/// `Ok(None)` when the entry is to be skipped: a link (live or dangling) or
/// anything other than a regular file.
///
/// The note is opened by `open_vault_component`, which follows no link and
/// does not hang on a FIFO; the bytes come from the opened handle. A socket
/// fails the open and is returned as the open's io error (nothing read). Any
/// other open, read or UTF-8 failure is `VaultKitError::Io`; a missing file is
/// an error.
///
/// Not `read_contained_vault_file`: its lexical gate refuses names the walk
/// imports and it refuses where the walk skips.
pub(crate) fn read_vault_walk_entry(parent: &VaultDir, name: &OsStr) -> Result<Option<String>, VaultKitError> {
    match open_vault_component(parent, name, VaultComponentKind::File).map_err(VaultKitError::Io)? {
        VaultComponent::File(mut file) => {
            let mut text = String::new();
            file.read_to_string(&mut text).map_err(VaultKitError::Io)?;
            Ok(Some(text))
        }
        VaultComponent::Folder(_) | VaultComponent::Link | VaultComponent::WrongType => Ok(None),
    }
}

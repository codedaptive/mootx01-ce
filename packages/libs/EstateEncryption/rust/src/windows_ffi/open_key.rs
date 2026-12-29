//! An open `HKEY_CURRENT_USER` subkey and the FFI (`unsafe`) open that makes one.

use super::{
    wide, Hkey, RegCloseKey, RegCreateKeyExW, ERROR_SUCCESS, HKEY_CURRENT_USER,
    REG_OPTION_NON_VOLATILE,
};

/// An open HKCU subkey, closed on drop.
pub(super) struct OpenKey(pub(super) Hkey);

impl Drop for OpenKey {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful RegCreateKeyExW.
        unsafe {
            RegCloseKey(self.0);
        }
    }
}

/// Open `HKCU\<subkey>` with `access`, creating it if absent; read, write
/// and delete all open through here. A subkey this call creates gets, at
/// creation, an access list naming only the user this process runs as
/// (`OwnerOnlyAttributes`, S-570), so a read may create the subkey, and
/// creates it owner-only. An existing subkey is opened as it is: its list
/// is not changed here; setting the list on existing subkeys is mootx01's
/// upgrade step (S-570). A list that cannot be built fails the call before
/// `RegCreateKeyExW`, so nothing is created, read or written.
pub(super) fn open(subkey: &str, access: u32) -> Result<OpenKey, String> {
    let attributes =
        crate::owner_only_file::OwnerOnlyAttributes::for_registry_key().map_err(|e| e.to_string())?;
    let name = wide(subkey);
    let mut handle: Hkey = 0;
    // SAFETY: `name` is NUL-terminated and `attributes` (with the
    // descriptor it owns) outlives the call; the out pointers are valid
    // locals, and the disposition pointer may be null.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            name.as_ptr(),
            0,
            std::ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            access,
            attributes.as_ptr(),
            &mut handle,
            std::ptr::null_mut(),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("RegCreateKeyExW(HKEY_CURRENT_USER\\{subkey}) failed: {status}"));
    }
    Ok(OpenKey(handle))
}

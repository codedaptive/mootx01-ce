//! Deletes a value under an `HKEY_CURRENT_USER` subkey through FFI (`unsafe`).

use super::{open, wide, RegDeleteValueW, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, KEY_SET_VALUE};

/// Delete `value` under `HKCU\<subkey>`. A value that does not exist is
/// success: the record is gone either way. Deleting a value needs
/// `KEY_SET_VALUE` on its key.
pub(crate) fn registry_delete(subkey: &str, value: &str) -> Result<(), String> {
    let key = open(subkey, KEY_SET_VALUE)?;
    let name = wide(value);
    // SAFETY: `name` is NUL-terminated and outlives the call; `key.0` is
    // an open handle until `key` drops after this statement.
    let status = unsafe { RegDeleteValueW(key.0, name.as_ptr()) };
    if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
        return Err(format!("RegDeleteValueW({value}) failed: {status}"));
    }
    Ok(())
}

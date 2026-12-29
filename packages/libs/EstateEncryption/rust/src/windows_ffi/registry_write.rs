//! Sets a `REG_BINARY` value under an `HKEY_CURRENT_USER` subkey through FFI (`unsafe`).

use super::{open, wide, RegSetValueExW, ERROR_SUCCESS, KEY_SET_VALUE, REG_BINARY};

/// Set `value` under `HKCU\<subkey>` to `data` as `REG_BINARY`.
pub(crate) fn registry_write(subkey: &str, value: &str, data: &[u8]) -> Result<(), String> {
    let key = open(subkey, KEY_SET_VALUE)?;
    let name = wide(value);
    // SAFETY: `name` is NUL-terminated; `data` is a live slice of the
    // stated length (records are 32 bytes plus a path, far below u32).
    let status = unsafe {
        RegSetValueExW(key.0, name.as_ptr(), 0, REG_BINARY, data.as_ptr(), data.len() as u32)
    };
    if status != ERROR_SUCCESS {
        return Err(format!("RegSetValueExW({value}) failed: {status}"));
    }
    Ok(())
}

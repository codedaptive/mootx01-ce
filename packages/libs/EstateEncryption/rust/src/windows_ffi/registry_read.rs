//! Reads a `REG_BINARY` value under an `HKEY_CURRENT_USER` subkey through FFI (`unsafe`).

use super::{
    open, wide, RegQueryValueExW, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, KEY_QUERY_VALUE, REG_BINARY,
};

/// Read the `REG_BINARY` value `value` under `HKCU\<subkey>`; `Ok(None)`
/// when it does not exist.
pub(crate) fn registry_read(subkey: &str, value: &str) -> Result<Option<Vec<u8>>, String> {
    let key = open(subkey, KEY_QUERY_VALUE)?;
    let name = wide(value);
    let mut value_type = 0u32;
    let mut len = 0u32;
    // SAFETY: a null data pointer asks only for the size.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            std::ptr::null_mut(),
            &mut value_type,
            std::ptr::null_mut(),
            &mut len,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(format!("RegQueryValueExW({value}) failed: {status}"));
    }
    let mut data = vec![0u8; len as usize];
    // SAFETY: `data` has `len` writable bytes and `len` says so.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            std::ptr::null_mut(),
            &mut value_type,
            data.as_mut_ptr(),
            &mut len,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("RegQueryValueExW({value}) failed: {status}"));
    }
    if value_type != REG_BINARY {
        return Err(format!("{value} is registry type {value_type}, expected REG_BINARY"));
    }
    data.truncate(len as usize);
    Ok(Some(data))
}

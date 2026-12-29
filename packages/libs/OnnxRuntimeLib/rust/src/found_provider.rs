use std::ffi::c_void;

pub(crate) fn found_provider(hresult: i32, provider: *mut c_void) -> Result<Option<*mut c_void>, i32> {
    if hresult < 0 {
        return Err(hresult);
    }
    Ok((!provider.is_null()).then_some(provider))
}

#[cfg(test)]
#[path = "found_provider_tests.rs"]
mod tests;

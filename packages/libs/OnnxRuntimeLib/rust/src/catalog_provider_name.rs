use std::ffi::CString;

const E_INVALIDARG: i32 = 0x80070057u32 as i32;

pub(crate) fn catalog_provider_name(name: &str) -> Result<CString, i32> {
    CString::new(name).map_err(|_| E_INVALIDARG)
}

#[cfg(test)]
#[path = "catalog_provider_name_tests.rs"]
mod tests;

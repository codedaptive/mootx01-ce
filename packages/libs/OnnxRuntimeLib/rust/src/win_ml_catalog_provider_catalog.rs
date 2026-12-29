use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr;

use crate::catalog_provider_name::catalog_provider_name;
use crate::ep_ready_state::EpReadyState;
use crate::found_provider::found_provider;
use crate::provider_catalog::ProviderCatalog;
use crate::ready_state_from_raw::ready_state_from_raw;
use crate::win_ml_catalog::WinMlCatalog;

impl ProviderCatalog for WinMlCatalog {
    fn ready_state(&self, name: &str) -> Result<Option<EpReadyState>, i32> {
        let Some(provider) = find_provider(self, name)? else {
            return Ok(None);
        };
        let mut state = -1;
        // SAFETY: `provider` is a non-null provider handle owned by the live catalog in `self`, and `state` is a valid out-pointer.
        let hresult = unsafe { (self.get_ready_state)(provider, &mut state) };
        ready_state_from_raw(hresult, state).map(Some)
    }

    fn ensure_ready(&self, name: &str) -> Result<Option<()>, i32> {
        let Some(provider) = find_provider(self, name)? else {
            return Ok(None);
        };
        // SAFETY: `provider` is a non-null provider handle owned by the live catalog in `self`.
        let hresult = unsafe { (self.ensure_ready)(provider) };
        if hresult < 0 {
            Err(hresult)
        } else {
            Ok(Some(()))
        }
    }

    fn library_path(&self, name: &str) -> Option<PathBuf> {
        let provider = find_provider(self, name).ok().flatten()?;
        let mut size = 0usize;
        // SAFETY: `provider` is a non-null provider handle owned by the live catalog in `self`, and `size` is a valid out-pointer.
        if unsafe { (self.get_library_path_size)(provider, &mut size) } < 0 {
            return None;
        }
        let mut buffer = vec![0u8; size];
        // SAFETY: `buffer` holds exactly `buffer.len()` writable bytes for the call, and the optional bytes-used out-pointer is null as the header allows.
        if unsafe { (self.get_library_path)(provider, buffer.len(), buffer.as_mut_ptr().cast(), ptr::null_mut()) } < 0 {
            return None;
        }
        let end = buffer.iter().position(|byte| *byte == 0).unwrap_or(buffer.len());
        buffer.truncate(end);
        String::from_utf8(buffer).ok().filter(|path| !path.is_empty()).map(PathBuf::from)
    }
}

fn find_provider(catalog: &WinMlCatalog, name: &str) -> Result<Option<*mut c_void>, i32> {
    let name = catalog_provider_name(name)?;
    let mut provider: *mut c_void = ptr::null_mut();
    // SAFETY: `catalog.catalog` is the live catalog handle, `name` is NUL-terminated and outlives the call, the package family name may be null per the header, and `provider` is a valid out-pointer.
    let hresult = unsafe { (catalog.find_provider)(catalog.catalog, name.as_ptr(), ptr::null(), &mut provider) };
    found_provider(hresult, provider)
}

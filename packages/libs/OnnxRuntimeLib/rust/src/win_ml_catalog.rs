use std::ffi::{c_char, c_void, CStr};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

type Handle = *mut c_void;
type CreateFn = unsafe extern "system" fn(*mut Handle) -> i32;
type ReleaseFn = unsafe extern "system" fn(Handle);
type FindProviderFn = unsafe extern "system" fn(Handle, *const c_char, *const c_char, *mut Handle) -> i32;
type GetReadyStateFn = unsafe extern "system" fn(Handle, *mut i32) -> i32;
type EnsureReadyFn = unsafe extern "system" fn(Handle) -> i32;
type GetLibraryPathSizeFn = unsafe extern "system" fn(Handle, *mut usize) -> i32;
type GetLibraryPathFn = unsafe extern "system" fn(Handle, usize, *mut c_char, *mut usize) -> i32;

const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x8;
const NOT_RESOLVED: i32 = -1;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
}

pub(crate) struct WinMlCatalog {
    pub(crate) catalog: Handle,
    pub(crate) find_provider: FindProviderFn,
    pub(crate) get_ready_state: GetReadyStateFn,
    pub(crate) ensure_ready: EnsureReadyFn,
    pub(crate) get_library_path_size: GetLibraryPathSizeFn,
    pub(crate) get_library_path: GetLibraryPathFn,
    release: ReleaseFn,
}

impl WinMlCatalog {
    pub(crate) fn open(dll: &Path) -> Result<WinMlCatalog, i32> {
        let wide: Vec<u16> = dll.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: `wide` is a NUL-terminated UTF-16 path that outlives the call, and the reserved file argument is null as LoadLibraryExW requires.
        let module = unsafe { LoadLibraryExW(wide.as_ptr(), ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
        if module.is_null() {
            return Err(NOT_RESOLVED);
        }
        // SAFETY: `module` is a loaded module that is never freed, and each requested type is the STDAPI signature WinMLEpCatalog.h declares for that export.
        let (create, release, find_provider, get_ready_state, ensure_ready, get_library_path_size, get_library_path) = unsafe {
            (
                resolve::<CreateFn>(module, c"WinMLEpCatalogCreate")?,
                resolve::<ReleaseFn>(module, c"WinMLEpCatalogRelease")?,
                resolve::<FindProviderFn>(module, c"WinMLEpCatalogFindProvider")?,
                resolve::<GetReadyStateFn>(module, c"WinMLEpGetReadyState")?,
                resolve::<EnsureReadyFn>(module, c"WinMLEpEnsureReady")?,
                resolve::<GetLibraryPathSizeFn>(module, c"WinMLEpGetLibraryPathSize")?,
                resolve::<GetLibraryPathFn>(module, c"WinMLEpGetLibraryPath")?,
            )
        };
        let mut catalog: Handle = ptr::null_mut();
        // SAFETY: `create` is WinMLEpCatalogCreate from the loaded module and `catalog` is a valid out-pointer for one handle.
        let hresult = unsafe { create(&mut catalog) };
        if hresult < 0 {
            return Err(hresult);
        }
        if catalog.is_null() {
            return Err(NOT_RESOLVED);
        }
        Ok(WinMlCatalog { catalog, find_provider, get_ready_state, ensure_ready, get_library_path_size, get_library_path, release })
    }
}

impl Drop for WinMlCatalog {
    fn drop(&mut self) {
        // SAFETY: `self.catalog` is the non-null handle WinMLEpCatalogCreate returned, released exactly once here, and the module that owns `release` stays loaded.
        unsafe { (self.release)(self.catalog) }
    }
}

unsafe fn resolve<F: Copy>(module: *mut c_void, name: &CStr) -> Result<F, i32> {
    // SAFETY: the caller passes a loaded module handle, and `name` is NUL-terminated.
    let address = unsafe { GetProcAddress(module, name.as_ptr()) };
    if address.is_null() {
        return Err(NOT_RESOLVED);
    }
    // SAFETY: the caller names F as an `unsafe extern "system" fn` pointer, the same size as the non-null export address, whose real signature it matches.
    Ok(unsafe { std::mem::transmute_copy::<*mut c_void, F>(&address) })
}

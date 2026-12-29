use std::ffi::OsStr;
use std::ffi::OsString;

#[cfg(any(target_os = "macos", windows))]
pub(super) fn fold(component: &OsStr) -> OsString {
    component.to_string_lossy().to_lowercase().into()
}

#[cfg(not(any(target_os = "macos", windows)))]
pub(super) fn fold(component: &OsStr) -> OsString {
    component.to_os_string()
}
